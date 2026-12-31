use super::*;
use crate::geo::latlon_to_geo;
use crate::region::grid::{Field, RegionSpec, encode_river};
use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
use crate::settlement::city::footprint::CELL_M;

/// A dry, flat region at `[lat, lon]` in calendar `year`.
fn flat_grid(lat: f64, lon: f64, year: i32) -> RegionGrid {
    let spec = RegionSpec {
        inner_res: 129,
        apron_res: 65,
        ..RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(year),
            1,
        )
    };
    let field = |res: u32, size: f64| {
        let n = (res * res) as usize;
        Field::dry(res, size, vec![100.0; n], vec![[0; 4]; n])
    };
    RegionGrid {
        spec,
        inner: field(129, REGION_SIZE_M),
        apron: field(65, APRON_SIZE_M),
        boulders: vec![],
    }
}

/// A footprint `2 half` cells a side with the cells `built` says.
fn footprint(half: u32, built: impl Fn(u32, u32) -> bool) -> CityFootprint {
    let side = half * 2;
    CityFootprint {
        street_style: Default::default(),
        garden_suburbs: true,
        before_suburbs: Default::default(),
        name: "Test".into(),
        people: 50_000.0,
        people_per_ha: 200.0,
        style: Style::Medieval,
        frame: crate::region::frame::RegionFrame {
            center: geo_to_render(latlon_to_geo(0.0, 0.0)),
        }
        .basis(),
        seed: 1,
        cell_m: CELL_M,
        half,
        cells: (0..side * side)
            .map(|k| u8::from(built(k % side, k / side)))
            .collect(),
        towers: Vec::new(),
        atlas: [None; 2],
    }
}

/// Twice the signed area of the closed `ring` (positive counter-clockwise from above, with
/// `+z` south).
fn area2(ring: &[DVec2]) -> f64 {
    -ring.windows(2).map(|w| w[0].perp_dot(w[1])).sum::<f64>()
}

#[test]
fn a_block_of_cells_traces_to_its_square() {
    let fp = footprint(10, |i, j| (5..15).contains(&i) && (7..13).contains(&j));
    let ring = trace(&fp, false).expect("a ring");
    assert_eq!(ring.first(), ring.last());
    assert_eq!(ring.len(), 5, "{ring:?}");
    let (lo, hi) = ring
        .iter()
        .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(*p), hi.max(*p))
        });
    assert_eq!(lo, DVec2::new(-500.0, -300.0));
    assert_eq!(hi, DVec2::new(500.0, 300.0));
    assert!(
        (area2(&ring) / 2.0 - 600_000.0).abs() < 1.0,
        "{}",
        area2(&ring)
    );
}

#[test]
fn a_river_through_the_town_stays_inside_its_wall() {
    // Two banks 200 m apart (two empty columns), and a courtyard hole.
    let fp = footprint(20, |i, j| {
        (8..32).contains(&j)
            && ((5..19).contains(&i) || (21..35).contains(&i))
            && (i, j) != (10, 15)
    });
    let ring = trace(&fp, false).expect("a ring");
    let (lo, hi) = ring
        .iter()
        .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(*p), hi.max(*p))
        });
    assert_eq!((lo.x, hi.x), (-1_500.0, 1_500.0), "{ring:?}");
    assert!((area2(&ring) / 2.0 - 3_000.0 * 2_400.0).abs() < 1.0);
}

#[test]
fn a_smoothed_ring_rounds_its_corners_but_keeps_its_size() {
    let fp = footprint(20, |i, j| {
        let (x, z) = (f64::from(i) - 19.5, f64::from(j) - 19.5);
        x.hypot(z) < 12.0
    });
    let ring = trace(&fp, true).expect("a ring");
    let r: Vec<f64> = ring.iter().map(|p| p.length()).collect();
    let (min, max) = r
        .iter()
        .fold((f64::INFINITY, 0.0f64), |(a, b), &v| (a.min(v), b.max(v)));
    assert!(min > 1_050.0 && max < 1_250.0, "{min} {max}");
}

#[test]
fn gates_stand_round_the_ring_from_its_north_side() {
    // A 1.2 km by 1 km rectangle, counter-clockwise from its north-east corner.
    let ring = vec![
        DVec2::new(600.0, -500.0),
        DVec2::new(-600.0, -500.0),
        DVec2::new(-600.0, 500.0),
        DVec2::new(600.0, 500.0),
        DVec2::new(600.0, -500.0),
    ];
    let g = gates(&ring);
    assert_eq!(g.len(), MIN_GATES);
    // North, west, south and east of the middle.
    let mut g = g;
    g.sort_by(f64::total_cmp);
    assert_eq!(g, vec![600.0, 1_700.0, 2_800.0, 3_900.0]);
}

#[test]
fn runs_break_at_the_gates_and_the_water() {
    let ring = vec![
        DVec2::new(500.0, -500.0),
        DVec2::new(-500.0, -500.0),
        DVec2::new(-500.0, 500.0),
        DVec2::new(500.0, 500.0),
        DVec2::new(500.0, -500.0),
    ];
    let g = gates(&ring);
    let dry = runs(&ring, &g, |_| false);
    assert_eq!(dry.len(), 4);
    for r in &dry {
        let l = length(r);
        assert!((960.0..1_000.0).contains(&l), "{l}");
    }
    // A river 100 m wide across the east side, south of its gate.
    let wet = runs(&ring, &g, |p| p.x > 450.0 && (200.0..300.0).contains(&p.y));
    assert_eq!(
        wet.len(),
        5,
        "{:?}",
        wet.iter().map(|r| length(r)).collect::<Vec<_>>()
    );
    // No gates and no water: one closed ring.
    let whole = runs(&ring, &[], |_| false);
    assert_eq!(whole.len(), 1);
    assert_eq!(whole[0].first(), whole[0].last());
}

#[test]
fn beijing_before_its_ming_wall_has_its_rectangular_rule_wall() {
    let grid = flat_grid(39.9, 116.4, 1400);
    let ws = walls(&grid);
    let beijing = ws.iter().find(|w| w.name == "Beijing").unwrap_or_else(|| {
        panic!(
            "Beijing walled: {:?}",
            ws.iter().map(|w| &w.name).collect::<Vec<_>>()
        )
    });
    assert_eq!(beijing.build, Build::Rampart);
    assert!(beijing.runs.len() >= MIN_GATES, "{}", beijing.runs.len());
    // A rectangle square to the compass: every run's points share a latitude or a longitude
    // with its neighbours.
    for run in &beijing.runs {
        for w in run.windows(2) {
            let (dlat, dlon) = ((w[1][0] - w[0][0]).abs(), (w[1][1] - w[0][1]).abs());
            assert!(dlat < 1e-3 || dlon < 1e-3, "{w:?}");
        }
    }
    let secs = sections_of(&ws);
    assert!(secs.sections().iter().all(|s| s.era == Era::City));
}

/// The walls that came down for ring roads stand, on the roads' line, until they came down;
/// Moscow's White City wall, inside its Earth Town's box, keeps its own sections.
#[test]
fn ring_road_walls_stand_until_they_came_down() {
    let ids = |year: f64, at: [f64; 2]| {
        let (walls, _) = traced();
        let mut found: Vec<&str> = traced_standing(YearCe(year), at, 3_000.0)
            .map(|s| {
                walls
                    .iter()
                    .find(|w| w.holds(s.points[0]) && w.built == s.built)
                    .map_or("?", |w| w.id.as_str())
            })
            .collect();
        found.sort_unstable();
        found.dedup();
        found
    };
    let (vienna, moscow, beijing) = ([48.2085, 16.3725], [55.752, 37.6175], [39.9075, 116.3972]);
    assert_eq!(ids(1776.0, vienna), ["vienna-ring"]);
    assert_eq!(
        ids(1857.0, vienna),
        ["vienna-ring"],
        "the last year before Franz Joseph's decree"
    );
    assert!(ids(1929.0, vienna).is_empty(), "the Ringstraße from 1858");
    assert_eq!(
        ids(1700.0, moscow),
        ["moscow-bely-gorod", "moscow-zemlyanoy"]
    );
    assert_eq!(
        ids(1776.0, moscow),
        ["moscow-zemlyanoy"],
        "the White City's wall razed from 1775"
    );
    assert!(
        ids(1929.0, moscow).is_empty(),
        "the Garden Ring from the 1820s"
    );
    assert_eq!(
        ids(1526.0, beijing),
        ["beijing-inner"],
        "the outer city walled from 1553"
    );
    assert_eq!(ids(1929.0, beijing), ["beijing-inner", "beijing-outer"]);
    assert!(ids(1991.0, beijing).is_empty(), "the Second Ring Road");
    assert_eq!(
        ids(1200.0, [39.8805, 116.3480]),
        ["beijing-zhongdu"],
        "Jin Zhongdu stood 1153–1215"
    );
    assert_eq!(
        ids(1300.0, [39.9405, 116.3910]),
        ["beijing-dadu"],
        "Yuan Dadu stood 1267–1368"
    );
    assert!(
        !walls(&flat_grid(39.8805, 116.3480, 1200))
            .iter()
            .any(|w| w.name == "Zhongdu"),
        "Jin Zhongdu uses its traced wall, not a rule wall"
    );
    assert!(
        !walls(&flat_grid(39.9405, 116.3910, 1300))
            .iter()
            .any(|w| w.name == "Dadu"),
        "Yuan Dadu uses its traced wall, not a rule wall"
    );
    // While they stand their cities lay no rule wall; after, none either.
    for year in [1776, 1857, 1929] {
        let names: Vec<_> = walls(&flat_grid(48.21, 16.37, year))
            .into_iter()
            .map(|w| w.name)
            .collect();
        assert!(!names.iter().any(|n| n == "Vienna"), "{year}: {names:?}");
    }
}

#[test]
fn london_lost_its_wall_by_1776_but_had_it_in_1500() {
    let names = |year| {
        walls(&flat_grid(51.51, -0.1, year))
            .into_iter()
            .map(|w| w.name)
            .collect::<Vec<_>>()
    };
    assert!(
        !names(1776).iter().any(|n| n == "London"),
        "{:?}",
        names(1776)
    );
    assert!(
        names(1500).iter().any(|n| n == "London"),
        "{:?}",
        names(1500)
    );
}

#[test]
fn a_wall_lags_its_city_so_suburbs_spill_past_it() {
    // Beijing in 1776 has about twice its people of 1626, so the wall holds less than the city.
    let grid = flat_grid(39.9, 116.4, 1776);
    let fps = region_footprints(&grid);
    let now = fps.iter().find(|f| f.name == "Beijing").expect("Beijing");
    let city = city_of(now, YearCe(1776.0)).expect("recorded");
    let then = city.people_in(YearCe(1626.0)).expect("recorded in 1626");
    assert!(then < now.people, "{then} {}", now.people);
}

#[test]
fn a_walls_stone_is_its_citys() {
    let build = |id: &str| {
        let i = traced().0.iter().position(|w| w.id == id).expect(id);
        let sections: Vec<_> = traced().1.iter().filter(|(k, _)| *k == i).collect();
        assert!(!sections.is_empty(), "{id}");
        // The baked courses and the table agree.
        assert!(sections.iter().all(|(_, s)| s.build == traced().0[i].build));
        traced().0[i].build
    };
    assert_eq!(build("delhi-shahjahanabad"), Build::RedStone);
    assert_eq!(build("cairo-ayyubid"), Build::PaleStone);
    assert_eq!(build("rome"), Build::Masonry);
}

#[test]
fn region_walls_are_kept_per_region() {
    let grid = flat_grid(39.9, 116.4, 1776);
    let a = region_walls(&grid);
    let b = region_walls(&grid);
    assert!(Arc::ptr_eq(&a, &b));
    assert!(!a.sections().is_empty());
}

/// Nanjing's traced wall in 1950 opens where a river of the region crosses it, and only there
/// (the owner's shot: the river ran on under a wall without a gap).
#[test]
fn a_traced_wall_opens_where_a_river_crosses_it() {
    let (lat, lon, half_width) = (32.05, 118.79, 40.0);
    let dry = flat_grid(lat, lon, 1950);
    let mut wet = dry.clone();
    for field in [&mut wet.inner, &mut wet.apron] {
        for i in 0..field.elevation_m().len() {
            let res = field.res() as usize;
            let (x, _) = field.local_of((i / res) as u32, (i % res) as u32);
            field.river_mut()[i] = encode_river((half_width - x.abs()) as f32, 0.0, -0.5, x as f32);
            if x.abs() < half_width {
                field.water_level_m_mut()[i] = field.elevation_m()[i] + 1.0;
            }
        }
    }
    let nanjing = |s: &&Section| s.built == CalendarYear(1366);
    let year = YearCe(1950.0);
    let traced: Vec<Section> = traced_standing(year, [lat, lon], 100.0)
        .filter(nanjing)
        .cloned()
        .collect();
    let whole = |grid: &RegionGrid| -> Vec<Section> {
        traced
            .iter()
            .flat_map(|s| open_at_rivers(grid, s))
            .collect()
    };
    assert_eq!(whole(&dry), traced, "no river, no gap");
    let open = whole(&wet);
    let frame = wet.spec.frame().basis();
    let local = |[lat, lon]: [f64; 2]| {
        let (x, z) = frame
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .expect("near the centre");
        DVec2::new(x, z)
    };
    let (mut near, mut crossings) = (0, 0);
    for (sections, is_open) in [(&traced, false), (&open, true)] {
        for w in sections.iter().flat_map(|s| s.points.windows(2)) {
            let (a, b) = (local(w[0]), local(w[1]));
            if a.x.signum() != b.x.signum() {
                assert!(!is_open, "still across the river at {a}");
                crossings += 1;
            }
            // The wall comes up to the bank.
            near += usize::from(is_open && a.x.abs().min(b.x.abs()) < half_width + 10.0);
        }
    }
    assert!(
        crossings >= 2,
        "a river through the town crosses its ring twice"
    );
    assert!(
        near >= 2 * crossings,
        "{near} ends at {crossings} crossings"
    );
    let length = |s: &[Section]| -> f64 {
        let runs = s.iter().flat_map(|s| s.points.windows(2));
        runs.map(|w| local(w[0]).distance(local(w[1]))).sum()
    };
    let lost = length(&traced) - length(&open);
    assert!((100.0..1_500.0).contains(&lost), "{lost} m of wall gone");
}

/// The Qinhuai's surveyed course is the moat outside Nanjing's wall, and outside Jinling's before
/// it, whose south and west sides the Ming wall was raised on: it never meets either wall.
#[test]
fn the_qinhuai_runs_outside_nanjings_wall() {
    use crate::hydrology::surveyed_reaches::{locate, shipped};
    let reach = shipped()
        .iter()
        .find(|r| r.id == "nanjing")
        .expect("Nanjing");
    for (year, built) in [(1950.0, 1366), (1200.0, 932)] {
        let near = traced_standing(YearCe(year), [32.05, 118.78], 100.0)
            .inspect(|s| assert_eq!(s.built, CalendarYear(built)))
            .flat_map(|s| &s.points)
            .map(|p| locate(&reach.points, (p[0], p[1])).2)
            .fold(f64::INFINITY, f64::min);
        assert!((35.0..80.0).contains(&near), "{near} m in {year}");
    }
}

/// Until 200 CE the Euphrates washed the west side of Babylon's inner wall, and the palace and the
/// Hanging Gardens stood inside it (the owner, 2026-12-28: "Why are the gardens on farmland outside
/// the City wall?"). At each one's latitude the river lies west of the wall, and the wall west of it.
#[test]
fn babylons_wall_stands_between_the_river_and_the_gardens() {
    let age = YearsBp::of_year(-419);
    let river = crate::hydrology::today_rivers::past_rivers_at(age)
        .find(|p| p.river.name == "Shatt al Hillah")
        .expect("the river's old bed");
    let wall: Vec<[f64; 2]> = traced_standing(YearCe(-419.0), [32.538, 44.419], 100.0)
        .filter(|s| s.built == CalendarYear(-1799))
        .flat_map(|s| s.points.iter().map(|p| [p[0], p[1]]))
        .collect();
    // The westernmost crossing of the parallel through `lat`.
    let west = |line: &[[f64; 2]], lat: f64| {
        line.windows(2)
            .filter(|w| (w[0][0] - lat) * (w[1][0] - lat) <= 0.0 && w[0][0] != w[1][0])
            .map(|w| w[0][1] + (lat - w[0][0]) / (w[1][0] - w[0][0]) * (w[1][1] - w[0][1]))
            .fold(f64::INFINITY, f64::min)
    };
    let bed: Vec<[f64; 2]> = river.river.points.iter().map(|&(a, b)| [a, b]).collect();
    let m_per_deg = M_PER_DEG * 32.54_f64.to_radians().cos();
    for id in ["babylon-southern-palace", "babylon-hanging-gardens"] {
        let site = crate::landmarks::table::shipped()
            .entries
            .iter()
            .find(|e| e.id == id)
            .expect(id);
        let [lat, lon] = site.anchor;
        let (wall, river) = (west(&wall, lat), west(&bed, lat));
        let half = site.footprint.rect[0] / 2.0;
        assert!(
            (lon - wall) * m_per_deg > half + 20.0,
            "{id}: wall at {wall}"
        );
        assert!(
            (80.0..160.0).contains(&((wall - river) * m_per_deg)),
            "{id}: river at {river}, wall at {wall}"
        );
    }
}

#[test]
fn the_modern_town_lays_no_wall() {
    assert_eq!(wall_rule(Style::Modern), None);
    assert_eq!(wall_rule(Style::Colonial), None);
    assert!(walls(&flat_grid(39.9, 116.4, 1960)).is_empty());
}

#[test]
#[ignore = "prints the walls of a few cities, for tuning"]
fn print_walls() {
    for (lat, lon, year) in [
        (39.9, 116.4, 1776),
        (48.86, 2.35, 1500),
        (51.51, -0.1, 1500),
        (30.05, 31.25, 1500),
        (41.01, 28.97, 1500),
        (41.9, 12.5, 1500),
        (34.26, 108.94, 1500),
    ] {
        for w in walls(&flat_grid(lat, lon, year)) {
            let m: f64 = w
                .runs
                .iter()
                .map(|r| {
                    r.windows(2)
                        .map(|p| {
                            let k = p[0][0].to_radians().cos();
                            ((p[1][0] - p[0][0]) * 111_195.0)
                                .hypot((p[1][1] - p[0][1]) * k * 111_195.0)
                        })
                        .sum::<f64>()
                })
                .sum();
            println!(
                "{year} {} {:?} built {} runs {} wall {:.1} km",
                w.name,
                w.build,
                w.built,
                w.runs.len(),
                m / 1000.0
            );
        }
    }
}

#[test]
fn every_traced_section_belongs_to_a_wall_in_the_table() {
    let (walls, sections) = traced();
    assert_eq!(walls.len(), 85);
    let ids: std::collections::HashSet<_> = walls.iter().map(|w| &w.id).collect();
    assert_eq!(ids.len(), walls.len(), "a wall listed twice");
    let all = Sections::parse(include_bytes!(
        "../../../../../data/culture/cities/walls.tfl"
    ))
    .expect("baked walls");
    assert_eq!(sections.len(), all.sections().len());
    for (i, w) in walls.iter().enumerate() {
        assert!(
            sections.iter().any(|(j, _)| *j == i),
            "{} has no sections",
            w.id
        );
    }
    assert!(sections.iter().all(|(_, s)| s.era == Era::City));
}

#[test]
fn rome_in_1500_keeps_its_aurelian_wall_and_lays_no_rule_wall() {
    let grid = flat_grid(41.9, 12.5, 1500);
    assert!(
        !walls(&grid).iter().any(|w| w.name == "Rome"),
        "Rome's rule wall gives way to its traced one"
    );
    let rome = traced().0.iter().find(|w| w.id == "rome").expect("rome");
    let secs = region_walls(&grid);
    let traced_here = secs
        .sections()
        .iter()
        .filter(|s| rome.holds(s.points[0]))
        .count();
    assert!(traced_here > 0);
    assert!(
        secs.sections()
            .iter()
            .filter(|s| rome.holds(s.points[0]))
            .all(|s| s.build == Build::Masonry && s.built == CalendarYear(271))
    );
}

#[test]
fn traced_walls_stand_from_their_building_and_only_near_the_region() {
    let xian = traced().0.iter().find(|w| w.id == "xian").expect("xian");
    let near = |year: f64, at: [f64; 2]| {
        traced_standing(YearCe(year), at, REGION_SIZE_M)
            .filter(|s| xian.holds(s.points[0]))
            .count()
    };
    assert!(near(2020.0, [34.26, 108.94]) > 0);
    assert_eq!(near(1300.0, [34.26, 108.94]), 0, "built 1370");
    assert_eq!(near(2020.0, [51.5, -0.1]), 0, "far from London");
}

#[test]
fn the_wall_table_parses_and_rejects_a_bad_build() {
    let text = r#"{"walls": [{"id": "x", "city": null, "at": [1.0, 2.0], "half_km": [1.5, 2],
        "built": 1200, "until": 1800, "build": "masonry"}]}"#;
    let w = &traced_from_json(text).expect("parses")[0];
    assert_eq!(w.half_m, [1500.0, 2000.0]);
    assert!(w.stands(YearCe(1500.0)) && !w.stands(YearCe(1800.0)) && !w.stands(YearCe(1100.0)));
    assert!(w.holds([1.0, 2.0]) && !w.holds([1.1, 2.0]));
    let bad = text.replace("masonry", "glass");
    assert!(traced_from_json(&bad).is_err());
}

#[test]
fn every_named_city_of_the_wall_table_is_a_recorded_city_in_its_box() {
    for w in &traced().0 {
        let Some(name) = &w.city else { continue };
        assert!(
            shipped_cities()
                .iter()
                .any(|c| &c.name == name && w.holds([c.lat_deg, c.lon_deg])),
            "{}: no recorded {name} in its box",
            w.id
        );
    }
}

/// The share of `name`'s footprint at `[lat, lon]` in `year` that its traced wall encloses,
/// and the share of the enclosure it fills.
fn walled_shares(name: &str, lat: f64, lon: f64, year: i32) -> (f64, f64) {
    let grid = flat_grid(lat, lon, year);
    let fps = region_footprints(&grid);
    let fp = fps.iter().find(|f| f.name == name).expect(name);
    let city = city_of(fp, YearCe::year(year)).expect("recorded");
    let wall = traced_standing_for(city, YearCe::year(year)).expect("a traced wall");
    let reach = traced_reach_m(city, wall);
    let dry = vec![false; fp.cells.len()];
    let inside =
        traced_interior(&[wall], &fp.frame, fp.cell_m, fp.half, reach, &dry).expect("enclosed");
    let built: Vec<bool> = fp.cells.iter().map(|c| *c > 0).collect();
    let both = built
        .iter()
        .zip(&inside)
        .filter(|(b, i)| **b && **i)
        .count() as f64;
    let n_built = built.iter().filter(|b| **b).count() as f64;
    let n_inside = inside.iter().filter(|i| **i).count() as f64;
    eprintln!("{name} {year}: {n_built} built, {n_inside} enclosed, {both} both");
    (both / n_built, both / n_inside)
}

#[test]
fn a_city_fills_its_traced_wall_before_it_spills_past_it() {
    // Xi'an in 1500 and Rome (its Aurelian Wall far bigger than the town) keep inside.
    let (xian_in, _) = walled_shares("Xi'an", 34.261, 108.9423, 1500);
    assert!(xian_in > 0.9, "{xian_in}");
    let (rome_in, _) = walled_shares("Rome", 41.9, 12.48, 1500);
    assert!(rome_in > 0.9, "{rome_in}");
    let (jerusalem_in, _) = walled_shares("Jerusalem", 31.77668, 35.23416, 1538);
    assert!(jerusalem_in > 0.9, "{jerusalem_in}");
    // The dense medina and royal town occupy part of the larger traced enclosure.
    let (fez_in, _) = walled_shares("Fez", 34.0646, -4.9735, 1500);
    assert!(fez_in > 0.9, "{fez_in}");
}

#[test]
fn seoul_fills_its_circuit_over_the_gaps_where_it_fell() {
    let (seoul_in, _) = walled_shares("Seoul", 37.57, 126.98, 1500);
    assert!(seoul_in > 0.75, "{seoul_in}");
}

/// Seoul's wall stood in pieces in 1776 too: only the stretches left today were traced (picture,
/// 2026-12-25). It ran 18.6 km until the low ground's were pulled down for streets and trams.
#[test]
fn seouls_wall_runs_all_the_way_round_until_1913() {
    let km = |year: f64| {
        let k = 37.57_f64.to_radians().cos();
        let metres: f64 = traced_standing(YearCe(year), [37.57, 126.985], 100.0)
            .flat_map(|s| s.points.windows(2))
            .map(|w| (w[1][0] - w[0][0]).hypot((w[1][1] - w[0][1]) * k) * M_PER_DEG)
            .sum();
        metres / 1000.0
    };
    assert!((18.0..19.5).contains(&km(1776.0)), "{}", km(1776.0));
    assert!((13.5..15.0).contains(&km(1950.0)), "{}", km(1950.0));
}

#[test]
fn a_walled_shore_closes_against_the_water() {
    // Istanbul's land wall and its broken sea walls enclose the old city only with the sea
    // that bounds it: here the Marmara to the south and the Bosporus and Golden Horn to the
    // east and north, drawn coarsely.
    let grid = flat_grid(41.01, 28.97, 1500);
    let fps = region_footprints(&grid);
    let fp = fps
        .iter()
        .find(|f| f.name == "Constantinople")
        .expect("Constantinople");
    let city = city_of(fp, YearCe(1500.0)).expect("recorded");
    let wall = traced_standing_for(city, YearCe(1500.0)).expect("traced");
    let reach = traced_reach_m(city, wall);
    let side = fp.side();
    let sea: Vec<bool> = (0..side * side)
        .map(|k| {
            let (x, z) = fp.cell_centre(k % side, k / side);
            let (lat, lon) = geo_to_latlon(render_to_geo(fp.frame.local_to_dir(x, z)));
            lat < 41.0 || lon > 28.985 || (lat > 41.022 && lon > 28.94)
        })
        .collect();
    let dry = vec![false; sea.len()];
    let count = |m: Option<Vec<bool>>| m.map_or(0, |m| m.iter().filter(|c| **c).count());
    let open = count(traced_interior(
        &[wall],
        &fp.frame,
        fp.cell_m,
        fp.half,
        reach,
        &dry,
    ));
    let shut = count(traced_interior(
        &[wall],
        &fp.frame,
        fp.cell_m,
        fp.half,
        reach,
        &sea,
    ));
    assert!(shut > open * 2 && shut > 800, "{open} → {shut}");
}

#[test]
fn istanbul_walls_follow_their_historical_eras_without_stray_segments() {
    let has_built = |year: f64, built: i32| {
        traced_standing(YearCe(year), [41.015, 28.955], 5000.0)
            .any(|s| s.built == CalendarYear(built))
    };
    // Constantine's Wall (330–412) replaced by Theodosian land walls (413+).
    assert!(has_built(350.0, 330));
    assert!(!has_built(420.0, 330));
    assert!(!has_built(400.0, 413));
    assert!(has_built(413.0, 413));
    // Sea Walls (439–1870) and Genoese Galata Walls (1348–1863).
    assert!(has_built(1026.0, 439));
    assert!(!has_built(1900.0, 439));
    assert!(has_built(1500.0, 1348));
    assert!(!has_built(1900.0, 1348));
    // Topkapı Sur-ı Sultani walls (1459+).
    assert!(!has_built(1450.0, 1459));
    assert!(has_built(1470.0, 1459));
    // Stray Ortaköy/Yıldız segment removed.
    let stray = traced().1.iter().any(|(_, s)| {
        s.points
            .iter()
            .any(|p| (41.04..41.10).contains(&p[0]) && (28.995..29.10).contains(&p[1]))
    });
    assert!(!stray, "stray Ortaköy wall segment remains");
}

#[test]
fn alexandrias_medieval_wall_stays_with_the_old_city() {
    let standing = |lat, lon, year: i32| {
        let grid = flat_grid(lat, lon, year);
        let fps = region_footprints(&grid);
        let fp = fps.iter().find(|f| f.name == "Alexandria")?;
        let city = city_of(fp, YearCe::year(year))?;
        traced_standing_for(city, YearCe::year(year))
            .map(|i| (traced().0[i].id.as_str(), traced().0[i].build))
    };
    assert_eq!(
        standing(31.20009, 29.91874, 100),
        Some(("alexandria-ancient", Build::PaleStone))
    );
    assert_eq!(
        standing(31.20009, 29.91874, 1526),
        Some(("alexandria-arab", Build::PaleStone))
    );
    // Traced wall suppresses procedural ring wall at 1526.
    assert!(
        !walls(&flat_grid(31.20009, 29.91874, 1526))
            .iter()
            .any(|wall| wall.name == "Alexandria")
    );
    // Ottoman Turkish Town on the isthmus stays open outside the medieval enclosure.
    assert_eq!(standing(31.20082, 29.88723, 1776), None);
    assert!(
        !walls(&flat_grid(31.20082, 29.88723, 1776))
            .iter()
            .any(|wall| wall.name == "Alexandria")
    );
    assert_eq!(standing(31.20009, 29.91874, 1929), None);
    assert_eq!(standing(31.20009, 29.91874, 2026), None);
}

#[test]
fn aleppo_walls_in_stone_and_baghdad_in_mud_brick() {
    let build = |lat, lon| {
        walls(&flat_grid(lat, lon, 1500))
            .into_iter()
            .map(|w| (w.name, w.build))
            .collect::<Vec<_>>()
    };
    // Untraced STONE_MEDINA procedural stone wall check (Cairo, Alexandria and Damascus use traced ashlar walls).
    let aleppo = build(36.20, 37.16);
    assert!(
        aleppo
            .iter()
            .any(|(n, b)| n == "Aleppo" && *b == Build::PaleStone),
        "{aleppo:?}"
    );
    let baghdad = build(33.34, 44.4);
    assert!(baghdad.iter().all(|(_, b)| !b.is_masonry()), "{baghdad:?}");
}

#[test]
fn suzhou_keeps_its_earth_then_brick_traced_walls_and_encloses_its_footprint() {
    let at = [31.3108, 120.6211];
    let suzhou = |year: i32| {
        shipped_cities()
            .iter()
            .find(|c| c.name == "Suzhou" && c.years.contains(&YearCe::year(year)))
            .expect("Suzhou")
    };
    let (earth_idx, brick_idx) = (
        traced_standing_for(suzhou(26), YearCe(26.0)).expect("earth wall in 26 CE"),
        traced_standing_for(suzhou(1526), YearCe(1526.0)).expect("brick wall in 1526 CE"),
    );
    assert_eq!(traced().0[earth_idx].id, "suzhou-earth");
    assert_eq!(traced().0[earth_idx].build, Build::Earth);
    assert_eq!(traced().0[brick_idx].id, "suzhou-brick");
    assert_eq!(traced().0[brick_idx].build, Build::Rampart);
    assert_eq!(
        traced_standing_for(suzhou(1026), YearCe(1026.0)),
        Some(brick_idx)
    );
    assert_eq!(
        traced_standing_for(suzhou(1950), YearCe(1950.0)),
        Some(brick_idx)
    );
    assert_eq!(traced_standing_for(suzhou(1991), YearCe(1991.0)), None);
    assert_eq!(traced_standing_for(suzhou(2026), YearCe(2026.0)), None);
    assert_eq!(suzhou(26).name_in(YearCe(26.0)), "Wu");
    assert_eq!(suzhou(700).name_in(YearCe(700.0)), "Suzhou");
    assert_eq!(suzhou(1229).name_in(YearCe(1229.0)), "Pingjiang");
    assert_eq!(suzhou(1526).name_in(YearCe(1526.0)), "Suzhou");
    assert!(
        !walls(&flat_grid(at[0], at[1], 1526))
            .iter()
            .any(|w| w.name == "Suzhou")
    );
    let (in_wall, filled) = walled_shares("Suzhou", at[0], at[1], 1526);
    assert!(
        in_wall > 0.7 && filled > 0.4,
        "in_wall={in_wall:.2} filled={filled:.2}"
    );
}

#[test]
fn a_rule_walls_sections_know_the_town_inside_them() {
    let w = walls(&flat_grid(39.9, 116.4, 1400));
    let beijing = w
        .iter()
        .find(|w| w.name == "Beijing")
        .expect("Beijing's wall");
    let pts = beijing.runs.iter().flatten();
    let (lo, hi) = pts.fold(
        ([90.0f64, 180.0f64], [-90.0f64, -180.0f64]),
        |(lo, hi), p| {
            (
                [lo[0].min(p[0]), lo[1].min(p[1])],
                [hi[0].max(p[0]), hi[1].max(p[1])],
            )
        },
    );
    let [lat, lon] = beijing.inside;
    assert!(
        lat > lo[0] && lat < hi[0] && lon > lo[1] && lon < hi[1],
        "{:?} in {lo:?}..{hi:?}",
        beijing.inside
    );
    assert!(
        sections_of(&w)
            .sections()
            .iter()
            .all(|s| s.inside.is_some())
    );
}

#[test]
fn yazd_switches_from_kakuyid_to_muzaffarid_wall_and_opens_after_1935() {
    let standing_id = |year: i32| {
        let grid = flat_grid(31.9005, 54.3685, year);
        let fps = region_footprints(&grid);
        let fp = fps.iter().find(|f| f.name == "Yazd").expect("Yazd");
        let city = city_of(fp, YearCe::year(year)).expect("recorded Yazd");
        traced_standing_for(city, YearCe::year(year)).map(|i| traced().0[i].id.as_str())
    };
    assert_eq!(standing_id(1000), None);
    assert_eq!(standing_id(1150), Some("yazd-kakuyid"));
    assert_eq!(standing_id(1526), Some("yazd-muzaffarid"));
    assert_eq!(standing_id(1857), Some("yazd-muzaffarid"));
    assert_eq!(standing_id(1950), None);
    assert!(
        traced_standing(YearCe(2026.0), [31.9005, 54.3685], 2000.0)
            .next()
            .is_none()
    );

    let (muzaffarid_in, _) = walled_shares("Yazd", 31.9005, 54.3685, 1526);
    assert!(muzaffarid_in > 0.85, "{muzaffarid_in}");
}

#[test]
fn cairo_switches_from_fatimid_to_ayyubid_stone_walls_and_opens_after_1870() {
    let standing = |year: i32| {
        let grid = flat_grid(30.0494, 31.2602, year);
        let fps = region_footprints(&grid);
        let fp = fps
            .iter()
            .find(|f| f.name == "Cairo" || f.name == "al-Qahira")
            .expect("Cairo");
        let city = city_of(fp, YearCe::year(year)).expect("recorded Cairo");
        traced_standing_for(city, YearCe::year(year))
            .map(|i| (traced().0[i].id.as_str(), traced().0[i].build))
    };
    assert_eq!(standing(1000), None);
    assert_eq!(standing(1120), Some(("cairo-fatimid", Build::PaleStone)));
    assert_eq!(standing(1526), Some(("cairo-ayyubid", Build::PaleStone)));
    assert_eq!(standing(1857), Some(("cairo-ayyubid", Build::PaleStone)));
    assert_eq!(standing(1929), None);
    assert!(
        traced_standing(YearCe(2026.0), [30.0494, 31.2602], 2000.0)
            .next()
            .is_none()
    );

    let (ayyubid_in, walled_filled) = walled_shares("Cairo", 30.0494, 31.2602, 1526);
    assert!(ayyubid_in > 0.35, "{ayyubid_in}");
    assert!(walled_filled > 0.9, "{walled_filled}");
}

#[test]
fn damascus_keeps_traced_stone_walls_from_roman_antiquity_to_present() {
    let standing = |year: i32| {
        let grid = flat_grid(33.511612, 36.309102, year);
        let fps = region_footprints(&grid);
        let fp = fps.iter().find(|f| f.name == "Damascus").expect("Damascus");
        let city = city_of(fp, YearCe::year(year)).expect("recorded Damascus");
        traced_standing_for(city, YearCe::year(year))
            .map(|i| (traced().0[i].id.as_str(), traced().0[i].build))
    };
    assert_eq!(standing(-100), None);
    for year in [100, 750, 1526] {
        assert_eq!(
            standing(year),
            Some(("damascus-walls", Build::PaleStone)),
            "{year}"
        );
    }
    // Modern stops (2026) serve traced walls directly from traced_standing regardless of GHSL anchor.
    assert!(
        traced_standing(YearCe(2026.0), [33.511612, 36.309102], 2000.0)
            .any(|s| s.build == Build::PaleStone)
    );
    assert!(
        !walls(&flat_grid(33.511612, 36.309102, 1526))
            .iter()
            .any(|w| w.name == "Damascus")
    );
    let (_, walled_filled) = walled_shares("Damascus", 33.511612, 36.309102, 1526);
    assert!(walled_filled > 0.7, "{walled_filled}");
}

#[test]
fn delhi_walls_follow_their_seven_city_eras() {
    let has = |year: f64, lat: f64, lon: f64, built: i32| {
        traced_standing(YearCe(year), [lat, lon], 3000.0).any(|s| s.built == CalendarYear(built))
    };
    assert!(has(1200.0, 28.524, 77.181, 1052));
    assert!(!has(1350.0, 28.524, 77.181, 1052));
    assert!(has(1325.0, 28.513, 77.261, 1321));
    assert!(has(2026.0, 28.513, 77.261, 1321));
    assert!(has(1540.0, 28.6096, 77.2437, 1533));
    assert!(has(2026.0, 28.6096, 77.2437, 1533));
    assert!(has(1776.0, 28.6515, 77.2304, 1650));
    assert!(!has(1900.0, 28.6515, 77.2304, 1650));
}

#[test]
fn hanoi_has_dai_la_thang_long_and_nguyen_citadel_walls() {
    let (all_walls, _) = traced();
    let standing = |year: f64| {
        let mut ids: Vec<_> = all_walls
            .iter()
            .filter(|w| w.city.as_deref() == Some("Hanoi") && w.stands(YearCe(year)))
            .map(|w| w.id.as_str())
            .collect();
        ids.sort_unstable();
        ids
    };
    assert!(standing(800.0).is_empty());
    assert_eq!(standing(900.0), ["hanoi-dai-la"]);
    assert_eq!(standing(1526.0), ["hanoi-dai-la", "hanoi-thang-long"]);
    assert_eq!(standing(1850.0), ["hanoi-nguyen-citadel"]);
    assert!(standing(1929.0).is_empty());
    assert!(
        traced_standing(YearCe(2026.0), [21.035, 105.840], 4500.0)
            .next()
            .is_none()
    );
}

#[test]
fn xian_has_han_tang_and_ming_city_walls() {
    let (walls, _) = traced();
    let han = walls.iter().find(|w| w.id == "xian-han-changan").unwrap();
    let tang = walls.iter().find(|w| w.id == "xian-tang-changan").unwrap();
    let ming = walls.iter().find(|w| w.id == "xian").unwrap();
    assert_eq!(han.build, Build::Earth);
    assert_eq!(tang.build, Build::Earth);
    assert_eq!(ming.build, Build::Rampart);
    assert!(han.stands(YearCe(100.0)) && !han.stands(YearCe(600.0)));
    assert!(
        !tang.stands(YearCe(500.0)) && tang.stands(YearCe(700.0)) && !tang.stands(YearCe(1000.0))
    );
    assert!(
        !ming.stands(YearCe(1300.0)) && ming.stands(YearCe(1500.0)) && ming.stands(YearCe(2026.0))
    );
    assert!(
        traced_standing(YearCe(100.0), [34.315, 108.875], 5000.0)
            .any(|s| s.built == CalendarYear::from_chronology(-194).unwrap())
    );
    assert!(
        traced_standing(YearCe(700.0), [34.252, 108.943], 6000.0)
            .any(|s| s.built == CalendarYear(582))
    );
    let (in_tang, _) = walled_shares("Chang'an", 34.261, 108.9423, 700);
    assert!(in_tang > 0.9, "{in_tang}");
}

#[test]
fn ur_keeps_its_oval_rampart_through_the_neo_babylonian_revival() {
    let standing = |year: i32| {
        let grid = flat_grid(30.9615, 46.1052, year);
        let fps = region_footprints(&grid);
        let fp = fps.iter().find(|f| f.name == "Ur").expect("Ur");
        let city = city_of(fp, YearCe::year(year)).expect("recorded Ur");
        traced_standing_for(city, YearCe::year(year))
            .map(|i| (traced().0[i].id.as_str(), traced().0[i].build))
    };
    assert_eq!(standing(-2500), None);
    for year in [-2000, -1500, -550] {
        assert_eq!(standing(year), Some(("ur-rampart", Build::Earth)), "{year}");
    }
    assert!(
        traced_standing(YearCe(-300.0), [30.9615, 46.1052], 2000.0)
            .next()
            .is_none()
    );
}

#[test]
fn uruk_keeps_the_wall_of_gilgamesh_from_early_dynastic_to_parthian() {
    let standing = |year: i32| {
        let grid = flat_grid(31.3229, 45.6392, year);
        let fps = region_footprints(&grid);
        let fp = fps
            .iter()
            .find(|f| matches!(f.name.as_str(), "Uruk" | "Unug" | "Orchoi"))
            .expect("Uruk");
        let city = city_of(fp, YearCe::year(year)).expect("recorded Uruk");
        traced_standing_for(city, YearCe::year(year))
            .map(|i| (traced().0[i].id.as_str(), traced().0[i].build))
    };
    assert_eq!(standing(-3000), None);
    for year in [-2500, -1500, -250, 200] {
        assert_eq!(
            standing(year),
            Some(("uruk-gilgamesh-wall", Build::Earth)),
            "{year}"
        );
    }
    assert!(
        traced_standing(YearCe(400.0), [31.3229, 45.6392], 2000.0)
            .next()
            .is_none()
    );
}

#[test]
fn babylon_keeps_inner_and_outer_walls_without_touching_egyptian_babylon() {
    let standing = |year: i32| {
        let grid = flat_grid(32.5379, 44.4266, year);
        let fps = region_footprints(&grid);
        let fp = fps.iter().find(|f| f.name == "Babylon").expect("Babylon");
        let city = city_of(fp, YearCe::year(year)).expect("recorded Babylon");
        traced_standing_for(city, YearCe::year(year))
            .map(|i| (traced().0[i].id.as_str(), traced().0[i].build))
    };
    assert!(
        traced_standing(YearCe(-1900.0), [32.5379, 44.4266], 2000.0)
            .next()
            .is_none()
    );
    for year in [-1750, -550, 100] {
        assert_eq!(
            standing(year),
            Some(("babylon-inner", Build::Rampart)),
            "{year}"
        );
    }
    assert!(
        traced_standing(YearCe(300.0), [32.5379, 44.4266], 2000.0)
            .next()
            .is_none()
    );
    // Nebuchadnezzar II outer enclosure wall stands only from 600 BCE to 200 CE.
    let outer_built = CalendarYear::from_chronology(-600).unwrap();
    let inner_built = CalendarYear::from_chronology(-1800).unwrap();
    assert!(
        traced_standing(YearCe(-550.0), [32.5509, 44.4373], 3000.0)
            .any(|s| s.built == outer_built && s.build == Build::Rampart)
    );
    assert!(
        !traced_standing(YearCe(-1750.0), [32.5509, 44.4373], 3000.0)
            .any(|s| s.built == outer_built)
    );
    assert!(
        !traced_standing(YearCe(300.0), [32.5509, 44.4373], 3000.0).any(|s| s.built == outer_built)
    );
    // Egypt's Babylon must never inherit Iraq's walls.
    assert!(
        !traced_standing(YearCe(100.0), [30.0058, 31.2303], 3000.0).any(|s| s.built == inner_built)
    );
}

#[test]
fn nineveh_switches_from_citadel_to_sennacherib_stone_walls_until_612_bce() {
    let standing = |year: i32| {
        let grid = flat_grid(36.3571, 43.1555, year);
        let fps = region_footprints(&grid);
        let fp = fps
            .iter()
            .find(|f| matches!(f.name.as_str(), "Nineveh" | "Ninua"))
            .expect("Nineveh");
        let city = city_of(fp, YearCe::year(year)).expect("recorded Nineveh");
        traced_standing_for(city, YearCe::year(year))
            .map(|i| (traced().0[i].id.as_str(), traced().0[i].build))
    };
    assert_eq!(standing(-2000), None);
    for year in [-1500, -850] {
        assert_eq!(
            standing(year),
            Some(("nineveh-citadel", Build::Earth)),
            "{year}"
        );
    }
    assert_eq!(
        standing(-650),
        Some(("nineveh-sennacherib", Build::Masonry))
    );
    assert!(
        traced_standing(YearCe(-500.0), [36.3571, 43.1555], 3000.0)
            .next()
            .is_none()
    );
}

#[test]
fn hattusa_keeps_its_stone_socled_circuit_until_the_bronze_age_collapse() {
    let standing = |year: i32| {
        let grid = flat_grid(40.0148, 34.617, year);
        let fps = region_footprints(&grid);
        let fp = fps.iter().find(|f| f.name == "Hattusa").expect("Hattusa");
        let city = city_of(fp, YearCe::year(year)).expect("recorded Hattusa");
        traced_standing_for(city, YearCe::year(year))
            .map(|i| (traced().0[i].id.as_str(), traced().0[i].build))
    };
    assert_eq!(standing(-1600), None);
    for year in [-1500, -1300, -1200] {
        assert_eq!(
            standing(year),
            Some(("hattusa-walls", Build::Masonry)),
            "{year}"
        );
    }
    assert!(
        traced_standing(YearCe(-1000.0), [40.0148, 34.617], 2000.0)
            .next()
            .is_none()
    );
}

#[test]
fn zhengzhou_shang_city_stands_inside_its_erligang_rampart() {
    let standing = |year: i32| {
        let grid = flat_grid(34.751, 113.681, year);
        let fps = region_footprints(&grid);
        let fp = fps
            .iter()
            .find(|f| f.name == "Zhengzhou Shang City")
            .expect("Zhengzhou Shang City");
        let city = city_of(fp, YearCe::year(year)).expect("recorded Zhengzhou Shang City");
        traced_standing_for(city, YearCe::year(year))
            .map(|i| (traced().0[i].id.as_str(), traced().0[i].build))
    };
    assert_eq!(
        standing(-1500),
        Some(("zhengzhou-shang-wall", Build::Rampart))
    );
    assert!(
        traced_standing(YearCe(-1200.0), [34.7558, 113.6747], 2000.0)
            .next()
            .is_none()
    );
}

#[test]
fn linzi_adds_the_tian_small_city_beside_the_great_city() {
    let great = CalendarYear::from_chronology(-550).unwrap();
    let small = CalendarYear::from_chronology(-386).unwrap();
    let near = |year: f64, at| {
        traced_standing(YearCe(year), at, 3000.0)
            .map(|s| s.built)
            .collect::<Vec<_>>()
    };
    assert!(near(-450.0, [36.872, 118.3596]).contains(&great));
    assert!(!near(-450.0, [36.8485, 118.3362]).contains(&small));
    assert!(near(-300.0, [36.8485, 118.3362]).contains(&small));
    assert!(near(400.0, [36.872, 118.3596]).is_empty());
}

#[test]
fn mari_keeps_its_circular_rampart_until_hammurabi() {
    let standing = |year: i32| {
        let grid = flat_grid(34.5502, 40.888, year);
        let fps = region_footprints(&grid);
        let fp = fps.iter().find(|f| f.name == "Mari").expect("Mari");
        let city = city_of(fp, YearCe::year(year)).expect("recorded Mari");
        traced_standing_for(city, YearCe::year(year))
            .map(|i| (traced().0[i].id.as_str(), traced().0[i].build))
    };
    for year in [-2500, -1800] {
        assert_eq!(
            standing(year),
            Some(("mari-rampart", Build::Rampart)),
            "{year}"
        );
    }
    // The outer dyke rings the rampart until both are abandoned.
    let built = |year: f64| {
        traced_standing(YearCe(year), [34.5502, 40.888], 1500.0)
            .map(|s| s.build)
            .collect::<Vec<_>>()
    };
    assert!(built(-2000.0).contains(&Build::Earth));
    assert!(built(-1500.0).is_empty());
}

#[test]
fn mycenae_and_nimrud_keep_their_citadel_walls() {
    let standing = |name: &str, at: [f64; 2], year: i32| {
        let grid = flat_grid(at[0], at[1], year);
        let fps = region_footprints(&grid);
        let fp = fps.iter().find(|f| f.name == name).expect(name);
        let city = city_of(fp, YearCe::year(year)).expect(name);
        traced_standing_for(city, YearCe::year(year))
            .map(|i| (traced().0[i].id.as_str(), traced().0[i].build))
    };
    assert_eq!(
        standing("Mycenae", [37.7304, 22.757], -1300),
        Some(("mycenae-cyclopean", Build::Masonry))
    );
    assert_eq!(
        standing("Nimrud", [36.099, 43.3289], -800),
        Some(("nimrud-citadel", Build::Masonry))
    );
    assert!(
        traced_standing(YearCe(-500.0), [36.099, 43.3289], 1500.0)
            .next()
            .is_none()
    );
}

#[test]
fn dur_sharrukin_stands_walled_from_sargon_to_the_fall_of_assyria() {
    let near = |year: f64| traced_standing(YearCe(year), [36.5036, 43.2338], 1500.0).count();
    assert_eq!(near(-720.0), 0);
    assert!(near(-700.0) >= 10);
    assert_eq!(near(-600.0), 0);
}

#[test]
fn kairouan_traced_circuit_starts_with_the_historic_ramparts() {
    let present = |year| {
        traced_standing(year, [35.6785, 10.101], 1500.)
            .any(|s| s.built == CalendarYear::from_chronology(1772).unwrap())
    };
    assert!(!present(YearCe(1771.)));
    assert!(present(YearCe(1772.)));
    assert!(present(YearCe(2026.)));
}

#[test]
fn jaisalmer_traced_circuit_starts_with_the_historic_ramparts() {
    let present = |year| {
        traced_standing(year, [26.9127, 70.9127], 1500.)
            .any(|s| s.built == CalendarYear::from_chronology(1156).unwrap())
    };
    assert!(!present(YearCe(1155.)));
    assert!(present(YearCe(1156.)));
    assert!(present(YearCe(2026.)));
}

#[test]
fn harar_traced_circuit_starts_with_the_historic_ramparts() {
    let present = |year| {
        traced_standing(year, [9.3093, 42.1371], 1500.)
            .any(|s| s.built == CalendarYear::from_chronology(1560).unwrap())
    };
    assert!(!present(YearCe(1559.)));
    assert!(present(YearCe(1560.)));
    assert!(present(YearCe(2026.)));
}

/// Constantinople's sea walls close the circuit its land walls leave open on the shores:
/// in 1450 its footprint fills that circuit round its point by Hagia Sophia out to the
/// peninsula's tip, where with the land walls' box alone it stopped in a straight line
/// east of Hagia Sophia (1450 renders, 2026-12-21). The palace walls join from 1459.
#[test]
fn constantinople_fills_its_sea_walls_out_to_the_tip() {
    let ids = |city: &RecordedCity, year: f64| -> Vec<&str> {
        traced_circuit_for(city, YearCe(year))
            .into_iter()
            .map(|w| traced().0[w].id.as_str())
            .collect()
    };
    let grid = flat_grid(41.0086, 28.9802, 1450);
    let fps = region_footprints(&grid);
    let fp = fps
        .iter()
        .find(|f| f.name == "Constantinople")
        .expect("Constantinople");
    let city = city_of(fp, YearCe(1450.0)).expect("recorded");
    assert_eq!(ids(city, 1450.0), ["istanbul", "istanbul-sea-walls"]);
    assert_eq!(
        ids(city, 1500.0),
        ["istanbul", "istanbul-sea-walls", "istanbul-topkapi"]
    );
    // The cell at the Hagia Irene, inside the sea walls by the tip: enclosed by the circuit,
    // not by the land walls alone, and built.
    let circuit = traced_circuit_for(city, YearCe(1450.0));
    let reach = circuit
        .iter()
        .map(|&w| traced_reach_m(city, w))
        .fold(0.0, f64::max);
    let dry = vec![false; fp.cells.len()];
    let enclosed = |walls: &[usize]| {
        traced_interior(walls, &fp.frame, fp.cell_m, fp.half, reach, &dry).expect("a circuit")
    };
    let (x, z) = fp
        .frame
        .dir_to_local(geo_to_render(latlon_to_geo(41.0095, 28.9810)))
        .unwrap();
    let side = fp.side();
    let cell = |v: f64| (v / fp.cell_m + f64::from(fp.half)).floor() as usize;
    let k = cell(z) * side as usize + cell(x);
    assert!(enclosed(&circuit)[k]);
    assert!(!enclosed(&circuit[..1])[k]);
    assert!(fp.cells[k] > 0);
}

#[test]
fn isfahans_wall_leaves_the_shahs_square_open() {
    for year in [1600, 1655] {
        let grid = flat_grid(32.6572, 51.6776, year);
        let square =
            crate::landmarks::for_region_in(crate::landmarks::table::shipped(), &grid.spec)
                .into_iter()
                .find(|p| p.entry.id == "naqsh-e-jahan")
                .expect("the square stands");
        let all = walls(&grid);
        let wall = all.iter().find(|w| w.name == "Esfahan").expect("a wall");
        let frame = grid.spec.frame().basis();
        let mut near = 0;
        for run in &wall.runs {
            for pair in run.windows(2) {
                for k in 0..=8 {
                    let t = f64::from(k) / 8.;
                    let [lat, lon] = [0, 1].map(|i| pair[0][i] + (pair[1][i] - pair[0][i]) * t);
                    let dir = geo_to_render(latlon_to_geo(lat, lon));
                    let (x, z) = frame.dir_to_local(dir).unwrap();
                    let p = DVec2::new(x, z);
                    assert!(
                        !square.contains(p, -PROBE_M),
                        "{year}: the wall crosses the square"
                    );
                    near += usize::from(square.contains(p, 100.));
                }
            }
        }
        assert!(near > 0, "{year}: the wall still comes up to the square");
    }
}

/// A ring's centroid is its area's, wherever it stands, whichever way it runs and however its
/// vertices crowd; a ring with no area gives its vertices' mean.
#[test]
fn a_rings_centroid_is_its_areas() {
    let at = DVec2::new(1_200.0, -700.0);
    // An L of 300 by 100 m and 100 by 100 m, one side's vertices crowded.
    let l = [
        [0.0, 0.0],
        [100.0, 0.0],
        [200.0, 0.0],
        [250.0, 0.0],
        [300.0, 0.0],
        [300.0, 100.0],
        [100.0, 100.0],
        [100.0, 200.0],
        [0.0, 200.0],
        [0.0, 0.0],
    ]
    .map(|[x, z]| at + DVec2::new(x, z));
    let want = at + DVec2::new((150.0 * 3.0 + 50.0) / 4.0, (50.0 * 3.0 + 150.0) / 4.0);
    assert!(centroid(&l).distance(want) < 1e-6, "{}", centroid(&l));
    let back: Vec<DVec2> = l.iter().rev().copied().collect();
    assert!(centroid(&back).distance(want) < 1e-6);
    let line = [at, at + DVec2::X * 10.0, at];
    assert!(centroid(&line).distance(at + DVec2::X * 10.0 / 3.0) < 1e-6);
}

/// A recorded city's own row standing in `year` with its people then.
fn standing_city(name: &str, year: i32) -> (&'static RecordedCity, f64) {
    let y = YearCe(f64::from(year));
    crate::settlement::recorded::shipped_cities()
        .iter()
        .find(|c| c.name == name && c.years.contains(&y))
        .and_then(|c| Some((c, c.people_in(y)?)))
        .unwrap_or_else(|| panic!("no {name} in {year}"))
}

/// The hectares `fp` builds, and how many of them lie within `city`'s traced walls.
fn built_and_walled(fp: &CityFootprint, city: &RecordedCity, year: i32) -> (f64, f64) {
    let walls = traced_circuit_for(city, YearCe(f64::from(year)));
    let reach = walls
        .iter()
        .map(|&w| traced_reach_m(city, w))
        .fold(0.0, f64::max);
    let dry = vec![false; fp.cells.len()];
    let inside = traced_interior(&walls, &fp.frame, fp.cell_m, fp.half, reach, &dry)
        .expect("a closed circuit");
    let hectares = |n: usize| n as f64 * fp.cell_m * fp.cell_m / 1e4;
    let walled = fp.cells.iter().zip(&inside).filter(|(v, i)| **v > 0 && **i);
    (fp.area_ha(), hectares(walled.count()))
}

/// Nanjing's million of 1950 spread at the usual density over the farmland outside the wall
/// (Tony's shot, 2026-12-25). They lived in the south of the walled city.
#[test]
fn nanjing_in_1950_fills_the_ground_its_map_shades() {
    let (city, people) = standing_city("Nanjing", 1950);
    let grid = flat_grid(city.lat_deg, city.lon_deg, 1950);
    let all = crate::settlement::city::footprint::footprints(&grid, std::slice::from_ref(city));
    let [fp] = all.as_slice() else {
        panic!("{} footprints", all.len());
    };
    assert_eq!(fp.people, people);
    let (built, walled) = built_and_walled(fp, city, 1950);
    assert!((1_450.0..1_750.0).contains(&built), "{built} ha");
    assert!(walled > built * 0.88, "{walled} of {built} ha inside");
    let holds = |lat: f64, lon: f64| {
        let (x, z) = fp
            .frame
            .dir_to_local(crate::geo::geo_to_render(crate::geo::latlon_to_geo(
                lat, lon,
            )))
            .unwrap();
        fp.built_over_local(x, z)
    };
    assert!(
        holds(32.0415, 118.7788),
        "Xinjiekou, the middle of the city"
    );
    assert!(holds(32.0100, 118.7750), "the suburb outside Zhonghua Gate");
    assert!(!holds(32.0220, 118.7480), "the fields west of the Qinhuai");
    assert!(!holds(32.0800, 118.7700), "the open north inside the wall");
}

#[test]
fn a_full_walled_city_packs_in_before_it_spreads_past_its_gates() {
    for (name, years) in [
        ("Beijing", [1776, 1857, 1950].as_slice()),
        ("Xian", &[1776, 1900, 1950]),
        ("Suzhou", &[1857, 1950]),
        ("Datong", &[1950]),
    ] {
        for &year in years {
            let (city, people) = standing_city(name, year);
            let grid = flat_grid(city.lat_deg, city.lon_deg, year);
            let fp = footprint_of(&grid, city, people, YearsBp::of_year(year));
            let (built, walled) = built_and_walled(&fp, city, year);
            assert!(
                walled > built * 0.8,
                "{name} {year}: {walled} of {built} ha"
            );
        }
    }
    // A town with room to spare keeps its usual density.
    let (city, people) = standing_city("Xian", 1450);
    let grid = flat_grid(city.lat_deg, city.lon_deg, 1450);
    let fp = footprint_of(&grid, city, people, YearsBp::of_year(1450));
    assert_eq!(fp.people_per_ha, 150.0);
}

#[test]
fn beijings_outer_city_counts_as_inside_its_walls_while_it_stands() {
    let ids = |year: i32| -> Vec<&str> {
        let (city, _) = standing_city("Beijing", year);
        traced_circuit_for(city, YearCe(f64::from(year)))
            .into_iter()
            .map(|w| traced().0[w].id.as_str())
            .collect()
    };
    assert_eq!(ids(1450), ["beijing-inner"]);
    assert_eq!(ids(1776), ["beijing-inner", "beijing-outer"]);
}

/// Their recorded points lay outside their own walls, and so did the towns.
#[test]
fn kaifeng_and_hue_stand_inside_their_walls() {
    for name in ["Kaifeng", "Hue"] {
        let (city, people) = standing_city(name, 1857);
        let grid = flat_grid(city.lat_deg, city.lon_deg, 1857);
        let fp = footprint_of(&grid, city, people, YearsBp::of_year(1857));
        let (built, walled) = built_and_walled(&fp, city, 1857);
        assert!(walled > built * 0.9, "{name}: {walled} of {built} ha");
    }
}

/// The Yangtze flows 2.6 km south of Jingzhou's wall. The town filled the fields between them
/// and left the ends of its walled ground empty (1900 picture, 2026-12-25).
#[test]
fn a_river_beyond_the_fields_closes_no_town() {
    let (city, people) = standing_city("Jingzhou", 1900);
    let grid = flat_grid(city.lat_deg, city.lon_deg, 1900);
    let fp = footprint_of(&grid, city, people, YearsBp::of_year(1900));
    let walls = traced_circuit_for(city, YearCe(1900.0));
    let reach = walls
        .iter()
        .map(|&w| traced_reach_m(city, w))
        .fold(0.0, f64::max);
    let side = fp.side();
    let enclosed = |river_m: f64| {
        let river: Vec<bool> = (0..side * side)
            .map(|k| fp.cell_centre(k % side, k / side).1 > river_m)
            .collect();
        traced_interior(&walls, &fp.frame, fp.cell_m, fp.half, reach, &river)
            .expect("a closed circuit")
            .iter()
            .filter(|inside| **inside)
            .count()
    };
    assert_eq!(enclosed(2_600.0), enclosed(f64::MAX));
}

#[test]
fn srirangapatna_has_traced_fort_walls_and_kaveri_runs_north() {
    use crate::hydrology::surveyed_reaches::{locate, shipped};
    let (city, people) = standing_city("Srirangapatna", 1776);
    assert!(
        (city.lat_deg - 12.4225).abs() < 1e-4 && (city.lon_deg - 76.6835).abs() < 1e-4,
        "Srirangapatna should centre inside the fort, got ({}, {})",
        city.lat_deg,
        city.lon_deg
    );
    let grid = flat_grid(city.lat_deg, city.lon_deg, 1776);
    assert!(
        walls(&grid).iter().all(|w| w.name != "Srirangapatna"),
        "traced wall replaces the procedural rule wall"
    );
    let traced: Vec<Section> =
        traced_standing(YearCe(1776.0), [city.lat_deg, city.lon_deg], 2_000.0)
            .filter(|s| s.built == CalendarYear(1454))
            .cloned()
            .collect();
    assert_eq!(traced.len(), 6, "six rampart runs around four gates");
    assert!(traced.iter().all(|s| s.build == Build::Masonry));
    let reach = shipped()
        .iter()
        .find(|r| r.id == "srirangapatna")
        .expect("srirangapatna surveyed reach");
    let min_dist = traced
        .iter()
        .flat_map(|s| &s.points)
        .map(|p| locate(&reach.points, (p[0], p[1])).2)
        .fold(f64::INFINITY, f64::min);
    assert!(
        min_dist > 100.0,
        "Kaveri north branch should pass outside the fort wall, got {min_dist:.1} m"
    );
    let fp = footprint_of(&grid, city, people, YearsBp::of_year(1776));
    let (built, walled) = built_and_walled(&fp, city, 1776);
    assert!(
        walled > 50.0,
        "fort should enclose >50 ha, got {walled:.1} of {built:.1}"
    );
}

#[test]
fn a_rule_wall_beside_a_river_follows_the_dry_bank() {
    // Place an east-west river immediately south of a town centre so a procedural
    // footprint cell edge overhangs into the water before `pull_off_banks`.
    let (city, people) = standing_city("Mysore", 1776);
    let dry = flat_grid(city.lat_deg, city.lon_deg, 1776);
    let mut wet = dry.clone();
    // River centre z = 340 m south of city centre, half-width 60 m (spans z in [280, 400]).
    // Because the town centre is at z = 0, a band of the south edge overhangs into the water.
    let (river_z, half_w) = (340.0f64, 60.0f64);
    for field in [&mut wet.inner, &mut wet.apron] {
        let res = field.res() as usize;
        for j in 0..res {
            for i in 0..res {
                let idx = j * res + i;
                let (_, z) = field.local_of(j as u32, i as u32);
                let dist = (z - river_z).abs();
                field.river_mut()[idx] =
                    encode_river((half_w - dist) as f32, 0.0, -0.5, (z - river_z) as f32);
                if dist < half_w {
                    field.water_level_m_mut()[idx] = field.elevation_m()[idx] + 2.0;
                }
            }
        }
    }
    let fp = footprint_of(&wet, city, people, YearsBp::of_year(1776));
    let ws = walls(&wet);
    let mysore = ws
        .iter()
        .find(|w| w.name == "Mysore")
        .expect("Mysore walled");
    let frame = wet.spec.frame().basis();
    let local = |p: [f64; 2]| {
        let (x, z) = frame
            .dir_to_local(geo_to_render(latlon_to_geo(p[0], p[1])))
            .expect("in region");
        DVec2::new(x, z)
    };
    let mut south_pts = 0usize;
    let mut wet_pts = 0usize;
    for p in mysore.runs.iter().flatten() {
        if wet_at(&wet, geo_to_render(latlon_to_geo(p[0], p[1]))).unwrap_or(false) {
            wet_pts += 1;
        }
        let l = local(*p);
        if l.y > 150.0 && l.y <= river_z - half_w + 5.0 {
            south_pts += 1;
        }
    }
    assert_eq!(wet_pts, 0, "pulled rule wall vertices must stay dry");
    assert!(
        south_pts > 0,
        "riverside wall should survive along the dry north bank (fp people={})",
        fp.people
    );
}

#[test]
fn a_wall_over_the_water_is_pulled_back_to_its_bank() {
    // A river 120 m wide runs east along the south side of a town 1 km by 600 m, which reaches
    // 30 m into it.
    let (river_z, half_w) = (330.0, 60.0);
    let mut grid = flat_grid(0.0, 0.0, 1776);
    for (field, size) in [(&mut grid.inner, 3_000.0), (&mut grid.apron, 4_000.0)] {
        let res = field.res();
        let n = (res * res) as usize;
        *field = Field::dry(res, size, vec![100.0; n], vec![[0; 4]; n]);
        for i in 0..res * res {
            let off = field.local_of(i / res, i % res).1 - river_z;
            let i = i as usize;
            field.river_mut()[i] = encode_river((half_w - off.abs()) as f32, 0.5, 0.0, off as f32);
            field.water_level_m_mut()[i] = 102.0;
        }
    }
    let fp = footprint(10, |i, j| (5..15).contains(&i) && (7..13).contains(&j));
    let wet = |p: &DVec2| wet_at(&grid, fp.frame.local_to_dir(p.x, p.y)).unwrap();
    let ring = trace(&fp, false).expect("a ring");
    let wet_corners = ring.iter().filter(|p| wet(p)).count();
    assert!(wet_corners >= 2, "{ring:?}");

    let pulled = pull_off_banks(&grid, &fp, &ring);
    assert_eq!(pulled.first(), pulled.last());
    let south: Vec<_> = pulled
        .iter()
        .filter(|p| p.y > 200.0 && p.x.abs() < 400.0)
        .collect();
    assert!(south.len() > 30, "{}", south.len());
    for p in south {
        assert!(!wet(p) && (220.0..270.0).contains(&p.y), "{p}");
    }
    // The north side stands where it did.
    assert!(pulled.iter().any(|p| (p.y + 300.0).abs() < 1e-9));

    // On dry ground, and round no town, nothing moves.
    let dry = flat_grid(0.0, 0.0, 1776);
    let on = |m: f64, side: f64| (m.abs() - side).abs() < 1e-9;
    let on_the_ring = |p: &DVec2| on(p.x, 500.0) || on(p.y, 300.0);
    assert!(pull_off_banks(&dry, &fp, &ring).iter().all(on_the_ring));
    let nowhere = footprint(10, |_, _| false);
    assert!(
        pull_off_banks(&grid, &nowhere, &ring)
            .iter()
            .all(on_the_ring)
    );
    // Too short a ring is no wall.
    assert_eq!(pull_off_banks(&grid, &fp, &ring[..3]), ring[..3]);
}

/// Montreal's stone wall stood at the 1776 stop and had come down by 1820.
#[test]
fn montreal_keeps_its_stone_wall_until_the_nineteenth_century() {
    let standing = |year: i32| {
        traced_standing(YearCe::year(year), [45.5058, -73.5551], 500.0)
            .map(|s| s.build)
            .collect::<Vec<_>>()
    };
    assert_eq!(standing(1700), []);
    // Eight runs, one between each gate and the next.
    assert_eq!(standing(1776), [Build::Masonry; 8]);
    assert_eq!(standing(1820), []);
    let grid = flat_grid(45.5031, -73.5545, 1776);
    let footprints = region_footprints(&grid);
    let town = footprints.iter().find(|f| f.name == "Montreal").unwrap();
    let city = city_of(town, YearCe::year(1776)).expect("recorded Montreal");
    assert!(traced_standing_for(city, YearCe::year(1776)).is_some());
}
