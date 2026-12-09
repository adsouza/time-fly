use super::*;
use crate::geo::latlon_to_geo;
use crate::region::grid::{Field, RegionSpec};
use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
use crate::settlement::footprint::CELL_M;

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
        name: "Test".into(),
        people: 50_000.0,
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
fn beijing_in_1776_has_its_rectangular_wall() {
    let grid = flat_grid(39.9, 116.4, 1776);
    let ws = walls(&grid);
    let beijing = ws.iter().find(|w| w.name == "Beijing").unwrap_or_else(|| {
        panic!(
            "Beijing walled: {:?}",
            ws.iter().map(|w| &w.name).collect::<Vec<_>>()
        )
    });
    assert_eq!(beijing.build, Build::Rampart);
    assert_eq!(beijing.built, 1626);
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
    let city = city_of(now).expect("recorded");
    let then = city.people_in(1626.0).expect("recorded in 1626");
    assert!(then < now.people, "{then} {}", now.people);
}

#[test]
fn region_walls_are_kept_per_region() {
    let grid = flat_grid(39.9, 116.4, 1776);
    let a = region_walls(&grid);
    let b = region_walls(&grid);
    assert!(Arc::ptr_eq(&a, &b));
    assert!(!a.sections().is_empty());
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
