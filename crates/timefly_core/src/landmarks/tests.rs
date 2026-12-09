use super::*;
use crate::deep_time::{StopCatalog, YearsBp};
use crate::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};

fn entry(id: &str) -> &'static Entry {
    table::shipped()
        .entries
        .iter()
        .find(|e| e.id == id)
        .unwrap_or_else(|| panic!("{id}"))
}

fn spec(lat: f64, lon: f64, year: i32) -> RegionSpec {
    RegionSpec::new(
        geo_to_render(latlon_to_geo(lat, lon)),
        YearsBp::of_year(year),
        7,
    )
}

fn param<'a>(s: &'a Stage, key: &str) -> &'a serde_json::Value {
    s.params.get(key).unwrap_or_else(|| panic!("{key}"))
}

#[test]
fn landmark_table_validates() {
    let t = table::shipped();
    assert!(t.entries.len() >= 4);
    assert!(t.entries.iter().any(|e| e.rank == 1));
    assert!(t.entries.iter().any(|e| e.rank == 2));
}

#[test]
fn the_validator_refuses_bad_tables() {
    let good = include_str!("../../../../data/landmarks/landmarks.json");
    let cases = [
        ("\"rank\": 1,", "\"rank\": 128,", "rank out of 1..=127"),
        ("\"from\": -2560", "\"from\": 0", "there is no year zero"),
        (
            "\"from\": -2560",
            "\"from\": -12000",
            "a stage starts before 12 ka",
        ),
        (
            "\"from\": 1356",
            "\"from\": -2600",
            "stages out of date order",
        ),
        (
            "\"tier\": 1,",
            "\"tier\": 2,",
            "tier must be 1 for ranks 1-79 and 92-99 and 2 otherwise (ruling L1)",
        ),
        (
            "\"shoulder_m\": 0.0,\n        \"height_m\": 0.0",
            "\"shoulder_m\": 0.0",
            "fixed ground needs its height",
        ),
        (
            "\"id\": \"giza-khafre\"",
            "\"id\": \"giza-khufu\"",
            "duplicate id",
        ),
    ];
    for (from, to, why) in cases {
        let bad = good.replacen(from, to, 1);
        assert_ne!(bad, good, "{from}");
        match Table::parse(&bad) {
            Err(TableError::Entry(_, got)) => assert_eq!(got, why),
            other => panic!("{from} -> {to}: {other:?}"),
        }
    }
    let uncited = good.replacen(
        "\"Lehner, M. (1997) The Complete Pyramids, Thames & Hudson, pp. 108-119\",\n            \"https://en.wikipedia.org/wiki/Great_Pyramid_of_Giza (base 230.3 m, height 146.6 m, now 138.5 m)\"",
        "\" \"",
        1,
    );
    assert_ne!(uncited, good);
    assert_eq!(
        Table::parse(&uncited),
        Err(TableError::Entry(
            "giza-khufu".into(),
            "a stage cites no source"
        ))
    );
    assert!(matches!(
        Table::parse("{\"version\": 1, \"entries\": [{}]}"),
        Err(TableError::Malformed(_))
    ));
}

#[test]
fn years_have_no_zero() {
    assert_eq!(table::astronomical(-1), 0.0);
    assert_eq!(table::astronomical(-2560), -2559.0);
    assert_eq!(table::astronomical(1356), 1356.0);
}

#[test]
fn stage_follows_the_stops() {
    let khufu = entry("giza-khufu");
    let casing = |year: i32| {
        stage_at(khufu, YearsBp::of_year(year)).map(|s| param(s, "casing").as_str().unwrap())
    };
    // Absent before it was built; smooth at 26 CE and 1026; stripped from 1526 on.
    assert_eq!(stage_at(khufu, YearsBp(5000.0)), None);
    assert_eq!(casing(-2560 + 1), Some("smooth"));
    assert_eq!(casing(26), Some("smooth"));
    assert_eq!(casing(1026), Some("smooth"));
    for year in [1526, 1776, 1929, 1991, 2026] {
        assert_eq!(casing(year), Some("stripped"), "{year}");
    }
    // 2560 BCE is 4,585 years before 2026 CE: built at that age, absent a year earlier.
    assert!(stage_at(khufu, crate::deep_time::bce_age(2560.0)).is_some());
    assert!(stage_at(khufu, crate::deep_time::bce_age(2561.0)).is_none());
}

#[test]
fn the_sphinx_sand_follows_the_record() {
    let sphinx = entry("giza-sphinx");
    let at = |year: i32| {
        let s = stage_at(sphinx, YearsBp::of_year(year)).unwrap();
        (
            param(s, "sand").as_str().unwrap(),
            param(s, "nose").as_bool().unwrap(),
        )
    };
    assert_eq!(at(26), ("shoulders", true));
    assert_eq!(at(1026), ("shoulders", true));
    assert_eq!(at(1526), ("shoulders", false));
    // Norden (1737) and Denon (1798) drew it buried to the shoulders.
    assert_eq!(at(1776), ("shoulders", false));
    // Baraize cleared it in 1925–1926; his 1931–1932 work removed the Roman stair.
    assert_eq!(at(1929), ("clear", false));
    assert_eq!(
        stage_at(sphinx, YearsBp::of_year(1929))
            .unwrap()
            .params
            .get("roman_stair"),
        Some(&serde_json::Value::Bool(true))
    );
    assert_eq!(at(2026), ("clear", false));
}

#[test]
fn every_stop_resolves_giza_deterministically() {
    for stop in StopCatalog::shipped().stops() {
        if stop.age.0 > 12_000.0 {
            continue;
        }
        let s = RegionSpec::new(geo_to_render(latlon_to_geo(29.98, 31.13)), stop.age, 7);
        let a = for_region(&s);
        let b = for_region(&s);
        assert_eq!(a, b);
        let ids: Vec<_> = a.iter().map(|p| p.entry.id.as_str()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted);
        // Every Giza landmark stands from 2500 BCE on.
        let built = stop.age.calendar_year() >= -2499.0;
        let giza = table::shipped()
            .entries
            .iter()
            .filter(|e| e.group == "giza")
            .count();
        assert_eq!(ids.len() == giza, built, "{:?} {ids:?}", stop.age);
    }
}

#[test]
fn region_query_is_framed_the_same_from_overlapping_regions() {
    // Two regions 90 km apart both reach Giza; each places Khufu on the same world point and
    // with the same footprint corners.
    let regions = [spec(29.98, 31.13, 2026), spec(30.5, 31.9, 2026)];
    let mut corners = vec![];
    for s in &regions {
        let placed = for_region(s);
        let khufu = placed
            .iter()
            .find(|p| p.entry.id == "giza-khufu")
            .expect("Khufu reaches both regions");
        let basis = s.frame().basis();
        let world = |p: DVec2| geo_to_latlon(render_to_geo(basis.local_to_dir(p.x, p.y)));
        let (lat, lon) = world(khufu.centre);
        assert!((lat - 29.97917).abs() < 1e-9 && (lon - 31.13417).abs() < 1e-9);
        corners.push(world(khufu.point(khufu.half.x, khufu.half.y)));
    }
    let (a, b) = (corners[0], corners[1]);
    // Within a centimetre (1e-7 degrees is about 1 cm).
    assert!(
        (a.0 - b.0).abs() < 1e-7 && (a.1 - b.1).abs() < 1e-7,
        "{a:?} {b:?}"
    );
}

#[test]
fn the_sphinx_faces_east() {
    let placed = for_region(&spec(29.98, 31.13, 2026));
    let sphinx = placed.iter().find(|p| p.entry.id == "giza-sphinx").unwrap();
    // Yaw 90°: its length runs east (+x).
    assert!(sphinx.axis.x > 0.999, "{:?}", sphinx.axis);
    assert!(sphinx.contains(sphinx.point(44.0, 22.0), 0.0));
    assert!(!sphinx.contains(sphinx.point(46.0, 0.0), 0.0));
    let khufu = placed.iter().find(|p| p.entry.id == "giza-khufu").unwrap();
    // Yaw 0°: its length runs north (-z).
    assert!(khufu.axis.y < -0.999, "{:?}", khufu.axis);
}

#[test]
fn far_regions_hold_no_landmarks() {
    assert!(
        for_region(&spec(51.5, -0.1, 2026))
            .iter()
            .all(|p| p.entry.group != "giza")
    );
}

#[test]
fn caption_radius_scales_with_size() {
    let (khufu, sphinx) = (entry("giza-khufu"), entry("giza-sphinx"));
    assert!(caption_radius_m(khufu) > caption_radius_m(sphinx));
    for e in &table::shipped().entries {
        let r = caption_radius_m(e);
        assert!(
            (CAPTION_RADIUS_MIN_M..=CAPTION_RADIUS_MAX_M).contains(&r),
            "{}",
            e.id
        );
        assert!(
            r >= e.reach_m(),
            "{} captions from inside its own footprint",
            e.id
        );
    }
    // At its anchor it captions; well past its radius it does not.
    let at = |lat: f64, lon: f64| {
        near(latlon_to_geo(lat, lon), YearsBp(0.0))
            .iter()
            .any(|n| n.entry.id == "giza-sphinx")
    };
    let [lat, lon] = sphinx.anchor;
    assert!(at(lat, lon));
    let step = 1.2 * caption_radius_m(sphinx) / 111_195.0;
    assert!(!at(lat - step, lon));
    assert_eq!(
        near(latlon_to_geo(lat, lon), YearsBp(0.0))[0].entry.id,
        "giza-sphinx"
    );
}

#[test]
fn parts_belong_to_a_whole_and_precincts_place() {
    let t = table::shipped();
    for e in t.entries.iter().filter(|e| e.part_of.is_some()) {
        let whole = entry(e.part_of.as_deref().unwrap());
        assert_eq!((whole.rank, &whole.group), (e.rank, &e.group), "{}", e.id);
    }
    assert_eq!(entry("giza-g1a").part_of.as_deref(), Some("giza-khufu"));
    // Khufu's precinct holds every Giza footprint.
    let s = spec(29.98, 31.13, 2026);
    let placed = for_region(&s);
    let khufu = placed.iter().find(|p| p.entry.id == "giza-khufu").unwrap();
    let area = khufu.precinct.expect("the Giza plateau");
    for p in placed.iter().filter(|p| p.entry.group == "giza") {
        for (a, c) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let q = p.point(a * p.half.x, c * p.half.y) - area.centre;
            assert!(q.dot(area.axis).abs() <= area.half.x, "{}", p.entry.id);
            assert!(
                q.dot(area.axis.perp()).abs() <= area.half.y,
                "{}",
                p.entry.id
            );
        }
    }
    // A part must name a whole of its own rank and group.
    let bad = table::shipped_text().replace(
        "\"part_of\": \"giza-menkaure\"",
        "\"part_of\": \"giza-nowhere\"",
    );
    assert!(Table::parse(&bad).is_err());
}

#[test]
fn parts_do_not_caption() {
    let [lat, lon] = entry("giza-g3c").anchor;
    let near = near(latlon_to_geo(lat, lon), YearsBp(0.0));
    assert!(near.iter().all(|n| n.entry.part_of.is_none()));
    assert!(near.iter().any(|n| n.entry.id == "giza-menkaure"));
}

#[test]
fn detailed_ranks_follow_the_owners_lines() {
    use super::table::detailed_rank;
    for r in [1, 41, 42, 79, 92, 99] {
        assert!(detailed_rank(r), "{r}");
    }
    for r in [80, 91, 100, 127] {
        assert!(!detailed_rank(r), "{r}");
    }
}
