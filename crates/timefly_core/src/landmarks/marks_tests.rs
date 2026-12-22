use super::*;

fn spec(lat: f64, lon: f64, year: i32) -> RegionSpec {
    RegionSpec::new(
        geo_to_render(latlon_to_geo(lat, lon)),
        YearsBp::of_year(year),
        7,
    )
}

/// The Condor's centre (OpenStreetMap way 48205159).
const CONDOR: [f64; 2] = [-14.69724, -75.12634];

#[test]
fn the_shipped_table_parses_with_the_mapped_figures() {
    let nazca = table().sites.iter().find(|s| s.id == "nazca").unwrap();
    for name in [
        "Condor",
        "Monkey",
        "Hummingbird",
        "Spider",
        "Hands",
        "Lizard",
        "Whale",
    ] {
        assert!(
            nazca.figures.iter().any(|f| f.name == name),
            "{name} missing"
        );
    }
    assert!(!nazca.fields.is_empty());
    // Tony, 2026-12-08: only what OpenStreetMap maps, no lines drawn by rule.
    assert!(nazca.lines.is_empty() && nazca.trapezoids.is_empty());
}

#[test]
fn the_table_refuses_bad_sites() {
    let good = include_str!("../../../../data/landmarks/nazca.json");
    assert!(Table::parse(good).is_ok());
    let no_source = good.replacen("\"sources\": [", "\"sources\": [], \"x\": [", 1);
    assert!(Table::parse(&no_source).is_err());
    let v2 = good.replacen("\"version\": 1", "\"version\": 2", 1);
    assert_eq!(Table::parse(&v2), Err(TableError::Version(2)));
}

#[test]
fn the_marks_stand_from_their_date_in_a_nazca_region() {
    let now = for_region(&spec(CONDOR[0], CONDOR[1], 2026));
    let strokes = now
        .iter()
        .filter(|m| matches!(m, Mark::Stroke { .. }))
        .count();
    let fills = now
        .iter()
        .filter(|m| matches!(m, Mark::Fill { .. }))
        .count();
    assert!(strokes > 1_500, "{strokes}");
    assert!(fills > 20, "{fills}");
    // Before they were drawn, none.
    assert!(for_region(&spec(CONDOR[0], CONDOR[1], -1000)).is_empty());
    // The southern Pacific lies outside the footprint of every mark.
    assert!(for_region(&spec(-32.0, -125.0, 2026)).is_empty());
    // Fills are wound one way, and every mark is a few metres to a few kilometres long.
    for m in &now {
        let (lo, hi) = m.bounds();
        assert!((hi - lo).length() < 12_000.0, "{m:?}");
        if let Mark::Fill { a, b, c } = *m {
            assert!((b - a).perp_dot(c - a) > 0.0);
            // Its centre is on it.
            assert_eq!(m.distance((a + b + c) / 3.0), 0.0);
        }
    }
}

#[test]
fn a_figure_lies_where_it_was_mapped() {
    let s = spec(CONDOR[0], CONDOR[1], 2026);
    let marks = for_region(&s);
    // The region's centre is the Condor's: its line passes within its 136 m span of it, and
    // about a dozen of its strokes lie within 70 m.
    let near = marks
        .iter()
        .filter(|m| matches!(m, Mark::Stroke { half, .. } if half[0] < 1.0))
        .filter(|m| m.distance(DVec2::ZERO) < 70.0)
        .count();
    assert!(near > 12, "{near}");
}

#[test]
fn a_stroke_tapers_and_measures_its_distance() {
    let m = Mark::Stroke {
        a: DVec2::ZERO,
        b: DVec2::new(100.0, 0.0),
        half: [10.0, 2.0],
    };
    assert_eq!(m.distance(DVec2::new(0.0, 9.0)), 0.0);
    assert!((m.distance(DVec2::new(100.0, 5.0)) - 3.0).abs() < 1e-9);
    assert!((m.distance(DVec2::new(-5.0, 0.0)) - 0.0).abs() < 1e-9);
    assert!((m.distance(DVec2::new(-15.0, 0.0)) - 5.0).abs() < 1e-9);
    let f = Mark::Fill {
        a: DVec2::ZERO,
        b: DVec2::new(10.0, 0.0),
        c: DVec2::new(0.0, 10.0),
    };
    assert_eq!(f.distance(DVec2::new(2.0, 2.0)), 0.0);
    assert!((f.distance(DVec2::new(5.0, -3.0)) - 3.0).abs() < 1e-9);
}

#[test]
fn the_caption_names_the_lines_near_them() {
    let (site, text, d) = near(CONDOR, YearsBp::of_year(2026), CAPTION_RADIUS_M).unwrap();
    assert_eq!(site.id, "nazca");
    assert_eq!(text, "Nazca lines · drawn from about 400 BCE");
    assert!(d < 70.0);
    assert!(near(CONDOR, YearsBp::of_year(-1000), CAPTION_RADIUS_M).is_none());
    assert!(near([-14.0, -76.5], YearsBp::of_year(2026), CAPTION_RADIUS_M).is_none());
}

#[test]
fn the_figures_keep_open_ground_round_them() {
    let s = spec(CONDOR[0], CONDOR[1], 2026);
    let areas = open_areas(&s);
    assert_eq!(areas.len(), 14);
    // The Condor's area holds the region's centre, with its margin all round.
    let condor = areas
        .iter()
        .find(|a| a.contains(DVec2::ZERO))
        .expect("the Condor's open ground");
    assert!(condor.half.x > OPEN_MARGIN_M + 40.0 && condor.half.y > OPEN_MARGIN_M + 50.0);
    assert!(open_areas(&spec(CONDOR[0], CONDOR[1], -1000)).is_empty());
}

/// On the Wickquasgeck Trail at the Bowery and Houston Street.
const BOWERY: [f64; 2] = [40.7243, -73.9922];

#[test]
fn the_wickquasgeck_trail_runs_down_manhattan_until_the_dutch_road() {
    let trail = table()
        .sites
        .iter()
        .find(|s| s.id == "wickquasgeck-trail")
        .expect("the hand-written marks load beside Nazca's");
    assert!(
        trail.stands(CalendarYear(1526))
            && !trail.stands(CalendarYear(1624))
            && !trail.stands(CalendarYear(1776))
    );
    let s = spec(BOWERY[0], BOWERY[1], 1526);
    let marks = for_region(&s);
    assert!(marks.len() > 10, "{} strokes", marks.len());
    // The region's centre lies on the trail, under its trodden width.
    let on = marks
        .iter()
        .map(|m| m.distance(DVec2::ZERO))
        .fold(f64::INFINITY, f64::min);
    assert!(on < 1.0, "{on} m off the trail");
    // Its open ground is a corridor along each leg, not the island: the centre is inside one,
    // a point 100 m off the trail in none.
    let areas = open_areas(&s);
    assert!(areas.iter().any(|a| a.contains(DVec2::ZERO)));
    assert!(areas.iter().all(|a| a.half.y < 10.0));
    let off = DVec2::new(100.0, 0.0);
    assert!(!areas.iter().any(|a| a.contains(off)));
    let (site, text, _) = near(BOWERY, YearsBp::of_year(1526), CAPTION_RADIUS_M).unwrap();
    assert_eq!(site.id, "wickquasgeck-trail");
    assert_eq!(text, "Wickquasgeck Trail · Lenape trail, walked until 1624");
    // Gone under the Dutch town's road.
    assert!(for_region(&spec(BOWERY[0], BOWERY[1], 1776)).is_empty());
    assert!(near(BOWERY, YearsBp::of_year(1776), CAPTION_RADIUS_M).is_none());
}

/// On the path to Rechtauck, half way along it to Corlears Hook.
const RECHTAUCK_PATH: [f64; 2] = [40.7135, -73.9807];
/// Sapohanikan's village (`data/culture/sites/americas.json`).
const SAPOHANIKAN: [f64; 2] = [40.7395, -74.009];

#[test]
fn bolton_s_paths_branch_off_the_trail_to_the_villages() {
    let paths = table()
        .sites
        .iter()
        .find(|s| s.id == "lenape-paths")
        .expect("the Lenape paths load beside the trail");
    assert!(paths.stands(CalendarYear(1526)) && !paths.stands(CalendarYear(1776)));
    // Each branch on Manhattan starts on the Wickquasgeck Trail, and Sapohanikan's ends at the
    // village.
    let trail = table()
        .sites
        .iter()
        .find(|s| s.id == "wickquasgeck-trail")
        .unwrap();
    let metres = |a: [f64; 2], b: [f64; 2]| {
        let k = 111_000.0;
        ((a[0] - b[0]) * k).hypot((a[1] - b[1]) * k * a[0].to_radians().cos())
    };
    let off_trail = |p: [f64; 2]| {
        trail.paths[0]
            .points
            .windows(2)
            .map(|w| {
                // Near enough a segment's line for points a few hundred metres apart.
                (0..=20)
                    .map(|i| {
                        let t = f64::from(i) / 20.0;
                        let q = [
                            w[0][0] + (w[1][0] - w[0][0]) * t,
                            w[0][1] + (w[1][1] - w[0][1]) * t,
                        ];
                        metres(p, q)
                    })
                    .fold(f64::INFINITY, f64::min)
            })
            .fold(f64::INFINITY, f64::min)
    };
    for name in [
        "Path to Rechtauck",
        "Path to Sapohanikan",
        "Path to Shepmoes",
    ] {
        let path = paths.paths.iter().find(|p| p.name == name).unwrap();
        let d = off_trail(path.points[0]);
        assert!(d < 40.0, "{name} starts {d} m off the trail");
    }
    let sapohanikan = paths
        .paths
        .iter()
        .find(|p| p.name == "Path to Sapohanikan")
        .unwrap();
    assert!(metres(*sapohanikan.points.last().unwrap(), SAPOHANIKAN) < 10.0);
    // Drawn and captioned in 1526, gone by 1776.
    let s = spec(RECHTAUCK_PATH[0], RECHTAUCK_PATH[1], 1526);
    let on = for_region(&s)
        .iter()
        .map(|m| m.distance(DVec2::ZERO))
        .fold(f64::INFINITY, f64::min);
    assert!(on < 1.0, "{on} m off the path");
    let (site, text, _) = near(RECHTAUCK_PATH, YearsBp::of_year(1526), CAPTION_RADIUS_M).unwrap();
    assert_eq!(site.id, "lenape-paths");
    assert_eq!(text, "Lenape paths · walked until the 1630s");
    assert!(near(RECHTAUCK_PATH, YearsBp::of_year(1776), CAPTION_RADIUS_M).is_none());
}

#[test]
fn the_table_refuses_a_bad_path() {
    let good = include_str!("../../../../data/landmarks/marks.json");
    assert!(Table::parse(good).is_ok());
    let thin = good.replacen("\"width_m\": 3.0", "\"width_m\": 0.0", 1);
    assert!(Table::parse(&thin).is_err());
    let backwards = good.replacen("\"until\": 1624", "\"until\": 900", 1);
    assert!(Table::parse(&backwards).is_err());
}

#[test]
fn the_atacama_giant_is_a_dated_ground_fill() {
    let at = [-19.94916, -69.63372];
    assert!(for_region(&spec(at[0], at[1], 500)).is_empty());
    let marks = for_region(&spec(at[0], at[1], 1526));
    assert!(marks.len() > 80);
    assert!(marks.iter().all(|m| matches!(m, Mark::Fill { .. })));
    assert_eq!(near(at, YearsBp::of_year(1526), 90.).unwrap().0.rank, 63);
}

#[test]
fn uffington_has_dated_chalk_and_open_turf_around_the_figure() {
    let at = [51.57792, -1.56690];
    assert!(for_region(&spec(at[0], at[1], -2000)).is_empty());
    let s = spec(at[0], at[1], 526);
    let marks = for_region(&s);
    assert!(marks.len() > 100 && marks.iter().all(|m| matches!(m, Mark::Chalk { .. })));
    assert_eq!(open_areas(&s).len(), 1);
    assert_eq!(near(at, YearsBp::of_year(526), 120.).unwrap().0.rank, 107);
}

/// Painted water keeps its quay's edge ([`QUAY_EDGE_M`]) inside its distance and its bounds,
/// and tapers between its ends as a stroke does.
#[test]
fn painted_water_measures_from_its_quays_edge() {
    let mark = Mark::Water {
        a: DVec2::new(-50.0, 20.0),
        b: DVec2::new(50.0, 20.0),
        half: [4.0, 12.0],
    };
    let across = |x: f64, d: f64| mark.distance(DVec2::new(x, 20.0 + d));
    // Halfway along, the half-width is 8 m.
    assert_eq!(across(0.0, 7.9 + QUAY_EDGE_M), 0.0);
    assert!((across(0.0, 10.0 + QUAY_EDGE_M) - 2.0).abs() < 1e-9);
    assert!((across(-50.0, -10.0 - QUAY_EDGE_M) - 6.0).abs() < 1e-9);
    assert!((across(50.0, 14.0 + QUAY_EDGE_M) - 2.0).abs() < 1e-9);
    assert!((mark.distance(DVec2::new(70.0, 20.0)) - (8.0 - QUAY_EDGE_M)).abs() < 1e-9);
    let r = 12.0 + QUAY_EDGE_M;
    let (lo, hi) = mark.bounds();
    assert!(lo.distance(DVec2::new(-50.0 - r, 20.0 - r)) < 1e-9, "{lo}");
    assert!(hi.distance(DVec2::new(50.0 + r, 20.0 + r)) < 1e-9, "{hi}");
}
