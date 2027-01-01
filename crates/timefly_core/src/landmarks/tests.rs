use super::*;
use crate::deep_time::{CalendarYear, StopCatalog, YearsBp};
use crate::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::landmarks::params::Params;
use crate::landmarks::params::monuments::{Casing, SphinxSand};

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

#[test]
fn bourtanges_dismantled_outer_defences_return_to_fields() {
    let e = entry("bourtange");
    let at = |year| Placed {
        entry: e,
        stage: stage_at(e, YearsBp::of_year(year)).unwrap(),
        centre: DVec2::ZERO,
        axis: DVec2::X,
        half: DVec2::from(e.footprint.rect) / 2.,
        precinct: None,
        ruins: None,
    };
    let outer = DVec2::new(242., 143.);
    assert!(at(1776).in_clearing(outer, 0.));
    assert!(!at(1929).in_clearing(outer, 0.));
    assert!(at(1929).in_clearing(DVec2::ZERO, 0.));
    assert!(at(2026).in_clearing(outer, 0.));
}

#[test]
fn jerichos_tower_is_visible_in_the_neolithic_and_again_in_the_excavation() {
    let visible = |year| {
        table::shipped()
            .entries
            .iter()
            .filter(|e| e.group == "jericho")
            .filter(|e| standing_at(e, YearsBp::of_year(year)).is_some())
            .map(|e| e.id.as_str())
            .collect::<Vec<_>>()
    };
    assert!(visible(-8999).is_empty());
    assert_eq!(visible(-7999), ["jericho-tower"]);
    assert!(visible(26).is_empty());
    assert_eq!(visible(2026), ["jericho-tower-excavation"]);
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
        (
            "\"rank\": 1,",
            "\"rank\": 9999,",
            "rank outside the catalog",
        ),
        (
            "\"from\": -2560",
            "\"from\": -320000",
            "a stage starts before 315 ka",
        ),
        (
            "\"from\": 1356",
            "\"from\": -2600",
            "stages out of date order",
        ),
        (
            "\"tier\": 1,",
            "\"tier\": 2,",
            "tier must be 1 for ranks 1-83 and 96-103 and 2 otherwise (ruling L1)",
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
        (
            "\"clear_m\": [400, 160]",
            "\"clear_m\": [900, 160]",
            "cleared ground must be positive and within the footprint",
        ),
        (
            "[-700.0, 860.0, 1709.4, 400.0]",
            "[-700.0, 860.0, 1709.4, 4.0]",
            "a relief knob lies too far, or its top or radius is out of range",
        ),
        (
            "[-700.0, 860.0, 1709.4, 400.0]",
            "[-7000.0, 860.0, 1709.4, 400.0]",
            "a relief knob lies too far, or its top or radius is out of range",
        ),
    ];
    for (from, to, why) in cases {
        let bad = good.replacen(from, to, 1);
        assert!(bad != good, "missing fixture value {from}");
        match Table::parse(&bad) {
            Err(TableError::Entry(_, got)) => assert_eq!(got, why),
            other => panic!("{from} -> {to}: {other:?}"),
        }
    }
    // A year zero never reaches the validator: the chronology field refuses it.
    match Table::parse(&good.replacen("\"from\": -2560", "\"from\": 0", 1)) {
        Err(TableError::Malformed(w)) => assert!(w.contains("there is no year zero"), "{w}"),
        other => panic!("year zero: {other:?}"),
    }
    let mut fixture: serde_json::Value = serde_json::from_str(good).unwrap();
    let entries = fixture["entries"].as_array_mut().unwrap();
    let bagan = entries.iter_mut().find(|e| e["group"] == "bagan").unwrap();
    let id = bagan["id"].as_str().unwrap().to_owned();
    let first = bagan["footprint"]["spots_m"][0].clone();
    for bad_spot in [
        serde_json::json!([first[0], first[1], 0]),
        serde_json::json!([1e7, first[1], first[2]]),
    ] {
        bagan["footprint"]["spots_m"][0] = bad_spot;
        let single = serde_json::json!({"version": 1, "entries": [&*bagan]});
        assert_eq!(
            Table::parse(&single.to_string()),
            Err(TableError::Entry(
                id.clone(),
                "cleared spots must have a radius and lie within the footprint"
            ))
        );
    }
    let khufu = entries
        .iter_mut()
        .find(|e| e["id"] == "giza-khufu")
        .unwrap();
    khufu["stages"][0]["sources"] = serde_json::json!([" "]);
    let uncited = serde_json::json!({"version": 1, "entries": [khufu]});
    assert_eq!(
        Table::parse(&uncited.to_string()),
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
    let year = |y| CalendarYear::from_chronology(y).unwrap().get();
    assert_eq!(year(-1), 0);
    assert_eq!(year(-2560), -2559);
    assert_eq!(year(1356), 1356);
}

#[test]
fn stage_follows_the_stops() {
    let khufu = entry("giza-khufu");
    let casing = |year: i32| {
        stage_at(khufu, YearsBp::of_year(year)).map(|s| match &s.params {
            Params::Pyramid(p) => p.casing,
            _ => panic!("Khufu is a pyramid"),
        })
    };
    // Absent before it was built; smooth at 26 CE and 1026; stripped from 1526 on.
    assert_eq!(stage_at(khufu, YearsBp(5000.0)), None);
    assert_eq!(casing(-2560 + 1), Some(Casing::Smooth));
    assert_eq!(casing(26), Some(Casing::Smooth));
    assert_eq!(casing(1026), Some(Casing::Smooth));
    for year in [1526, 1776, 1857, 1929, 1991, 2026] {
        assert_eq!(casing(year), Some(Casing::Stripped), "{year}");
    }
    // 2560 BCE is 4,585 years before 2026 CE: built at that age, absent a year earlier.
    assert!(stage_at(khufu, crate::deep_time::bce_age(2560.0)).is_some());
    assert!(stage_at(khufu, crate::deep_time::bce_age(2561.0)).is_none());
}

#[test]
fn hare_island_dates_its_masonry_fort_and_internal_buildings() {
    let fortress = entry("hare-island-fortress");
    let stage = |year| stage_at(fortress, YearsBp::of_year(year)).map(|stage| stage.from);
    assert_eq!(stage(1526), None);
    assert_eq!(stage(1739), None);
    assert_eq!(stage(1740), Some(CalendarYear(1740)));
    assert_eq!(stage(1746), Some(CalendarYear(1746)));
    assert_eq!(stage(1776), Some(CalendarYear(1749)));
}

#[test]
fn the_petersburg_spire_follows_fire_and_reconstruction() {
    let cathedral = entry("peter-and-paul-cathedral");
    let top = |year| stage_at(cathedral, YearsBp::of_year(year)).and_then(|stage| stage.top_m);
    assert_eq!(top(1526), None);
    assert_eq!(top(1733), Some(112.0));
    assert_eq!(top(1756), Some(45.0));
    assert_eq!(top(1776), Some(112.0));
    assert_eq!(top(1858), Some(122.5));
    assert_eq!(top(2026), Some(122.5));
}

#[test]
fn the_sphinx_sand_follows_the_record() {
    let sphinx = entry("giza-sphinx");
    let at = |year: i32| match &stage_at(sphinx, YearsBp::of_year(year)).unwrap().params {
        Params::Sphinx(p) => (p.sand, p.nose),
        _ => panic!("the Sphinx"),
    };
    assert_eq!(at(26), (SphinxSand::Shoulders, true));
    assert_eq!(at(1026), (SphinxSand::Shoulders, true));
    assert_eq!(at(1526), (SphinxSand::Shoulders, false));
    // Norden (1737) and Denon (1798) drew it buried to the shoulders.
    assert_eq!(at(1776), (SphinxSand::Shoulders, false));
    // Baraize cleared it in 1925–1926; his 1931–1932 work removed the Roman stair.
    assert_eq!(at(1929), (SphinxSand::Clear, false));
    assert!(matches!(
        &stage_at(sphinx, YearsBp::of_year(1929)).unwrap().params,
        Params::Sphinx(p) if p.roman_stair
    ));
    assert_eq!(at(2026), (SphinxSand::Clear, false));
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
        // Cairo's generic stadiums share the region; count Giza's own.
        let standing = a.iter().filter(|p| p.entry.group == "giza").count();
        assert_eq!(standing == giza, built, "{:?} {ids:?}", stop.age);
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
        assert!((lat - 29.9791714).abs() < 1e-9 && (lon - 31.1342156).abs() < 1e-9);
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

/// The ground point `north_m` and `east_m` metres from `[lat, lon]`.
fn offset([lat, lon]: [f64; 2], north_m: f64, east_m: f64) -> crate::geo::GeoDir {
    let m_per_deg = 111_195.0;
    latlon_to_geo(
        lat + north_m / m_per_deg,
        lon + east_m / (m_per_deg * lat.to_radians().cos()),
    )
}

/// The ground point `along` and `across` metres from `entry`'s anchor in its footprint frame.
fn in_frame(entry: &Entry, along: f64, across: f64) -> crate::geo::GeoDir {
    let (sin, cos) = entry.yaw_deg.to_radians().sin_cos();
    offset(
        entry.anchor,
        along * cos - across * sin,
        along * sin + across * cos,
    )
}

#[test]
fn carthage_baths_follow_the_shore_without_crossing_it() {
    let baths = entry("carthage-baths");
    let [length, width] = baths.footprint.rect;
    for along in [-0.5, 0.0, 0.5] {
        for across in [-0.5, 0.0, 0.5] {
            let point = geo_to_render(in_frame(baths, along * length, across * width));
            for year in [250.0, 2026.0] {
                assert!(
                    !crate::hydrology::coastmask::surveyed_water(
                        point,
                        crate::deep_time::CalendarYear(year as i32),
                    ),
                    "baths at ({along}, {across}) in {year}"
                );
            }
        }
    }
}

#[test]
fn caption_radius_scales_with_size() {
    let (khufu, sphinx) = (entry("giza-khufu"), entry("giza-sphinx"));
    let last = |e: &'static Entry| -> &'static Stage { e.stages.last().unwrap() };
    assert!(caption_radius_m(khufu, last(khufu)) > caption_radius_m(sphinx, last(sphinx)));
    for e in &table::shipped().entries {
        for s in &e.stages {
            let r = caption_radius_m(e, s);
            assert!(
                (CAPTION_RADIUS_MIN_M..=CAPTION_RADIUS_MAX_M).contains(&r),
                "{}",
                e.id
            );
        }
    }
    // At its anchor it captions; well past its reach it does not.
    let at = |geo| {
        near(geo, YearsBp(0.0))
            .iter()
            .any(|n| n.entry.id == "giza-sphinx")
    };
    assert!(at(in_frame(sphinx, 0.0, 0.0)));
    let past = sphinx.reach_m() + 1.2 * caption_radius_m(sphinx, last(sphinx));
    assert!(!at(offset(sphinx.anchor, -past, 0.0)));
    assert_eq!(
        near(in_frame(sphinx, 0.0, 0.0), YearsBp(0.0))[0].entry.id,
        "giza-sphinx"
    );
}

#[test]
fn a_mine_captions_over_its_farthest_hall() {
    let mine = entry("zipaquira-salt-cathedral");
    let names = |along: f64| {
        near(in_frame(mine, along, 0.0), YearsBp(0.0))
            .iter()
            .any(|n| n.entry.id == mine.id)
    };
    assert!(names(530.0));
    assert!(!names(600.0));
}

#[test]
fn footprint_distance_is_zero_inside_and_grows_off_each_side() {
    for id in ["giza-sphinx", "brooklyn-bridge", "world-trade-center"] {
        let e = entry(id);
        let [l, w] = e.footprint.rect;
        let d = |along: f64, across: f64| footprint_distance_m(e, in_frame(e, along, across));
        assert_eq!(d(0.0, 0.0), 0.0, "{id}");
        assert_eq!(d(0.45 * l, -0.45 * w), 0.0, "{id}");
        for (along, across) in [(l / 2.0 + 100.0, 0.0), (0.0, -(w / 2.0 + 100.0))] {
            assert!(
                (d(along, across) - 100.0).abs() < 1.0,
                "{id}: {}",
                d(along, across)
            );
        }
        let corner = d(l / 2.0 + 30.0, w / 2.0 + 40.0);
        assert!((corner - 50.0).abs() < 1.0, "{id}: {corner}");
    }
}

#[test]
fn a_long_bridge_captions_near_its_deck_not_across_the_city() {
    let bridge = entry("brooklyn-bridge");
    let wtc = entry("world-trade-center");
    let present = YearsBp(0.0);
    // At either end of the deck the bridge comes first, though the towers are closer to its
    // Manhattan end than its own middle is.
    let half = bridge.footprint.rect[0] / 2.0;
    for end in [-1.0, 1.0] {
        let here = near(in_frame(bridge, end * (half - 20.0), 0.0), present);
        assert_eq!(here[0].entry.id, "brooklyn-bridge", "{end}");
    }
    // A kilometre west of the towers, out on the Hudson, the trade center captions and the
    // bridge, 2 km off, does not.
    let hudson = offset(wtc.anchor, 0.0, -1_000.0);
    let here: Vec<&str> = near(hudson, present)
        .iter()
        .map(|n| n.entry.id.as_str())
        .collect();
    assert_eq!(here.first(), Some(&"world-trade-center"), "{here:?}");
    assert!(!here.contains(&"brooklyn-bridge"), "{here:?}");
    // A tall stage reaches farther than the same footprint lying low.
    let stage = |year: i32| {
        wtc.stages
            .iter()
            .find(|s| s.from == CalendarYear(year))
            .unwrap()
    };
    assert!(caption_radius_m(wtc, stage(1973)) > caption_radius_m(wtc, stage(2002)));
}

#[test]
fn a_stage_top_must_be_positive() {
    let bad = table::shipped_text().replacen("\"top_m\": 227.4", "\"top_m\": -1.0", 1);
    assert_ne!(bad, table::shipped_text());
    assert!(Table::parse(&bad).is_err());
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
fn the_champ_de_mars_is_open_ground_while_the_tower_stands() {
    // Tony, 2026-12-09: the generic forest covered the lawn and hid the tower's legs.
    let s = spec(48.8562, 2.2977, 2026);
    let placed = for_region(&s);
    let eiffel = placed
        .iter()
        .find(|p| p.entry.id == "eiffel-tower")
        .unwrap();
    let lawn = eiffel.precinct.expect("the Champ de Mars");
    let local = |lat: f64, lon: f64| {
        let (x, z) = s
            .frame()
            .basis()
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .unwrap();
        bevy_math::DVec2::new(x, z)
    };
    // The tower, the lawn's middle and its end by the École Militaire; not the Trocadéro
    // across the Seine.
    assert!(lawn.contains(eiffel.centre));
    assert!(lawn.contains(local(48.8556, 2.2985)));
    assert!(lawn.contains(local(48.8543, 2.3008)));
    assert!(!lawn.contains(local(48.8616, 2.2893)));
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
    // Central Park 17, Agra Fort 38, St Paul's 44 and the Red Fort 64 (added 2026-12-09) are in.
    for r in [1, 17, 38, 44, 45, 64, 83, 96, 103] {
        assert!(detailed_rank(r), "{r}");
    }
    for r in [84, 95, 104, 131, 134] {
        assert!(!detailed_rank(r), "{r}");
    }
}

#[test]
fn abu_simbel_stands_at_one_site_at_a_time() {
    let (old, new) = (entry("abu-simbel-original"), entry("abu-simbel"));
    // Placed in a region round the old site: the old temples until they were cut up in 1964,
    // the new ones from 1968 (the two sites are 208 m apart, in the same region).
    let placed = |year: i32| -> Vec<&str> {
        let [lat, lon] = old.anchor;
        for_region_in(table::shipped(), &spec(lat, lon, year))
            .iter()
            .map(|p| p.entry.id.as_str())
            .filter(|id| id.starts_with("abu-simbel"))
            .collect()
    };
    assert_eq!(placed(1929), ["abu-simbel-original"]);
    assert!(placed(1966).is_empty());
    assert_eq!(placed(1991), ["abu-simbel"]);
    // Only the standing site captions.
    let near = |year: i32| -> Vec<&str> {
        let [lat, lon] = new.anchor;
        near_in(
            table::shipped(),
            latlon_to_geo(lat, lon),
            YearsBp::of_year(year),
        )
        .iter()
        .map(|n| n.entry.id.as_str())
        .collect()
    };
    assert_eq!(near(1929), ["abu-simbel-original"]);
    assert_eq!(near(2026), ["abu-simbel"]);
    assert_eq!(
        stage_at(old, YearsBp::of_year(2026)).map(|s| s.state),
        Some(State::Moved)
    );
    assert_eq!(standing_at(old, YearsBp::of_year(2026)), None);
}

#[test]
fn task_28_stages_at_shipped_stops() {
    let stages = |id: &str, years: &[u32]| {
        let entry = entry(id);
        years
            .iter()
            .map(|&bp| stage_at(entry, YearsBp(f64::from(bp))).map(|s| s.from.chronology()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        stages("meroe-north", &[5000, 2000, 97, 0]),
        [None, Some(-200), Some(1834), Some(1976)]
    );
    assert_eq!(
        stages("potala", &[500, 250, 0]),
        [None, Some(1694), Some(1694)]
    );
    assert_eq!(
        stages("gobekli-tepe", &[12000, 11000, 5000, 35, 0]),
        [None, Some(-9500), Some(-8000), Some(-8000), Some(2018)]
    );
    assert_eq!(
        stages("parthenon", &[5000, 2000, 1000, 500, 250, 97, 0]),
        [
            None,
            Some(-432),
            Some(500),
            Some(1468),
            Some(1708),
            Some(1843),
            Some(2010)
        ]
    );
    assert_eq!(
        stages("monks-mound", &[2000, 1000, 500, 0]),
        [None, Some(900), Some(1350), Some(1350)]
    );
}

#[test]
fn task_29_resolves_the_extinct_city_and_the_changing_mosque_plot() {
    let shows =
        |id: &str, year: i32| standing_at(entry(id), YearsBp::of_year(year)).map(|s| s.from);
    assert_eq!(shows("baghdad", 640), None);
    assert_eq!(shows("baghdad", 850), Some(CalendarYear(766)));
    assert_eq!(shows("baghdad", 1026), Some(CalendarYear(941)));
    assert_eq!(shows("baghdad", 1526), None);
    assert_eq!(shows("burj-khalifa", 1991), None);
    assert_eq!(shows("burj-khalifa", 2026), Some(CalendarYear(2010)));
    assert_eq!(shows("kaaba-early", 640), Some(CalendarYear(605)));
    assert_eq!(shows("mecca", 640), None);
    assert_eq!(shows("kaaba-early", 850), None);
    assert_eq!(shows("mecca", 850), Some(CalendarYear(785)));
}

#[test]
fn american_landmarks_follow_the_flight_dates() {
    for (id, earlier, later, stage) in [
        ("cliff-palace", 1026, 1526, 1280),
        ("pueblo-bonito", 750, 1026, 1000),
        ("chan-chan", 1026, 1526, 1470),
        ("monte-alban", 26, 520, 200),
        ("akapana", 390, 520, 500),
        ("poverty-point", -1929, -1089, -1350),
    ] {
        let site = entry(id);
        assert!(stage_at(site, YearsBp::of_year(earlier)).is_none(), "{id}");
        assert_eq!(
            stage_at(site, YearsBp::of_year(later))
                .unwrap()
                .from
                .chronology(),
            stage,
            "{id}"
        );
    }
}

#[test]
fn the_castles_and_imperial_halls_change_at_their_construction_dates() {
    let from = |id, year| standing_at(entry(id), YearsBp::of_year(year)).map(|s| s.from);
    assert_eq!(from("lalibela-giyorgis", 1026), None);
    assert_eq!(from("st-basil", 1526), None);
    assert_eq!(from("temple-of-heaven", 1526), Some(CalendarYear(1420)));
    assert_eq!(from("temple-of-heaven", 1776), Some(CalendarYear(1751)));
    assert_eq!(from("alhambra-charles-v", 1526), None);
    assert_eq!(from("himeji", 1526), Some(CalendarYear(1346)));
    assert_eq!(from("himeji", 1929), Some(CalendarYear(1609)));
}

#[test]
fn every_p3_rank_has_a_present_day_landmark_or_terrain_mark() {
    let structures = table::shipped()
        .entries
        .iter()
        .filter(|entry| standing_at(entry, YearsBp(0.0)).is_some())
        .map(|entry| entry.rank);
    let terrain_marks = super::marks::table()
        .sites
        .iter()
        .filter(|site| site.stands(CalendarYear(crate::deep_time::PRESENT_YEAR_CE)))
        .map(|site| site.rank);
    let present: std::collections::BTreeSet<_> = structures.chain(terrain_marks).collect();
    let missing: Vec<_> = (96..=134).filter(|rank| !present.contains(rank)).collect();
    assert!(missing.is_empty(), "missing P3 ranks {missing:?}");
}

#[test]
fn jerusalems_shrine_and_stairheads_share_the_single_raised_platform() {
    let plaza = entry("rock-square");
    let shrine = entry("dome-of-the-rock");
    assert_eq!(plaza.ground.kind, GroundKind::Pad);
    assert!(plaza.ground.walled);
    assert_eq!(plaza.ground.height_m, Some(742.));
    assert_eq!(shrine.ground.kind, GroundKind::Fixed);
    assert_eq!(shrine.ground.height_m, plaza.ground.height_m);
    assert_eq!(plaza.stages[0].from, shrine.stages[0].from);
}

#[test]
fn grand_central_keeps_the_park_avenue_viaduct_clear() {
    let terminal = for_region(&spec(40.7528, -73.9772, 2026))
        .into_iter()
        .find(|p| p.entry.id == "grand-central")
        .unwrap();
    // East and south offsets from the anchor, sampled along the two mapped
    // carriageways and their bends in front of the 42nd Street doors.
    let north = terminal.north();
    for (east, south) in [
        (-68.9, 14.4),
        (-37.3, 50.2),
        (9.8, 74.5),
        (23.3, 70.5),
        (68.1, -10.4),
    ] {
        let road = terminal.centre + north.perp() * east - north * south;
        assert!(!terminal.contains(road, 4.), "{east}, {south}");
    }
    assert!(terminal.axis.perp().dot(-north) > 0.85);
}

/// Garzweiler's working front runs through its surveyed radii, straight between neighbours in
/// angle and closing on the first, with the margin outside it.
#[test]
fn an_open_pits_clearing_follows_its_working_front() {
    let e = table::shipped()
        .entries
        .iter()
        .find(|e| {
            e.stages
                .iter()
                .any(|s| matches!(&s.params, Params::OpenPit(p) if p.work_radii.is_some()))
        })
        .expect("a pit with a surveyed front");
    let stage = e
        .stages
        .iter()
        .find(|s| matches!(&s.params, Params::OpenPit(p) if p.work_radii.is_some()))
        .unwrap();
    let Params::OpenPit(pit) = &stage.params else {
        unreachable!()
    };
    let rays = pit.work_radii.as_ref().unwrap();
    let axis = DVec2::from_angle(0.6);
    let placed = Placed {
        entry: e,
        stage,
        centre: DVec2::new(500.0, -300.0),
        axis,
        half: DVec2::from(e.footprint.rect) / 2.,
        precinct: None,
        ruins: None,
    };
    let [a, b, _] = stage.pit_m().unwrap();
    let n = rays.len();
    for k in 0..n {
        let (this, next) = (f64::from(rays[k]), f64::from(rays[(k + 1) % n]));
        for part in [0.0, 0.25, 0.5, 0.75] {
            let front = this + (next - this) * part;
            let (s, c) = ((k as f64 + part) / n as f64 * std::f64::consts::TAU).sin_cos();
            for margin in [0.0, 40.0] {
                let at = |r: f64| {
                    let local = DVec2::new((a + margin) * r * c, (b + margin) * r * s);
                    placed.centre + axis * local.x + axis.perp() * local.y
                };
                assert!(placed.in_clearing(at(front - 0.01), margin), "{k} {part}");
                assert!(!placed.in_clearing(at(front + 0.01), margin), "{k} {part}");
            }
        }
    }
}
