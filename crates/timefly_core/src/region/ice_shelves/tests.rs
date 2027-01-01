use super::*;

fn in_year(year: i32, lat: f64, lon: f64) -> bool {
    stood(YearsBp::of_year(year), lat, lon)
}

/// The shelves' area (km²) between two corners `[south, west, north, east]` in `year` that was
/// lost by 2007: the map goes on over the land behind them, as ice gone in 2008.
fn lost_km2([s, w, n, e]: [f64; 4], year: i32) -> f64 {
    let step = 1.0 / map().per_deg as f64;
    let (rows, cols) = (((n - s) / step) as u32, ((e - w) / step) as u32);
    (0..rows)
        .map(|j| {
            let lat = s + (f64::from(j) + 0.5) * step;
            let cell = (step * 111.5).powi(2) * lat.to_radians().cos();
            let held = (0..cols)
                .map(|i| w + (f64::from(i) + 0.5) * step)
                .filter(|&lon| in_year(year, lat, lon) && !in_year(2007, lat, lon))
                .count();
            held as f64 * cell
        })
        .sum()
}

#[test]
fn each_shelf_stands_until_it_broke_up() {
    for (shelf, lat, lon, stands, gone) in [
        ("Larsen A", -64.85, -60.4, 1991, 1998),
        ("Larsen B", -65.5, -60.9, 2000, 2004),
        ("Larsen B's outer part", -65.35, -60.0, 1991, 2000),
        ("Prince Gustav Channel", -64.25, -58.7, 1991, 1998),
        ("Wordie", -69.2, -67.9, 1947, 1995),
        ("Wilkins", -70.05, -73.3, 1990, 2009),
    ] {
        for year in [1526, 1857, 1929, stands] {
            assert!(in_year(year, lat, lon), "{shelf} in {year}");
        }
        for year in [gone, 2015, 2026] {
            assert!(!in_year(year, lat, lon), "{shelf} in {year}");
        }
    }
    for (place, lat, lon) in [
        ("the Weddell Sea", -64.5, -57.0),
        ("off Larsen C", -66.5, -59.0),
        ("Marguerite Bay", -68.5, -69.5),
        ("the South Orkneys", -60.6, -45.5),
        ("the Ross Sea", -75.0, -170.0),
    ] {
        assert!(!in_year(1857, lat, lon), "{place}");
    }
}

/// Cook & Vaughan (2010) have Larsen A lose 3,624 km² of its 4,021 and Larsen B 9,166 of its
/// 12,190, by 2009.
#[test]
fn the_larsen_shelves_lose_their_surveyed_areas() {
    let (a, b) = ([-65.1, -62.0, -64.4, -58.5], [-66.2, -63.0, -65.1, -58.5]);
    let lost = lost_km2;
    assert!(
        (3_600.0..4_900.0).contains(&lost(a, 1857)),
        "{}",
        lost(a, 1857)
    );
    assert!(
        (7_300.0..9_300.0).contains(&lost(b, 1991)),
        "{}",
        lost(b, 1991)
    );
    assert!(
        (2_900.0..4_000.0).contains(&lost(b, 2001)),
        "{}",
        lost(b, 2001)
    );
    assert!(lost(b, 2003) < 100.0, "{}", lost(b, 2003));
}

#[test]
fn larsen_a_was_open_water_in_the_middle_holocene() {
    let (a, b) = ((-64.85, -60.4), (-65.5, -60.9));
    for (age, north) in [(1_500.0, true), (4_000.0, false), (8_000.0, true)] {
        assert_eq!(stood(YearsBp(age), a.0, a.1), north, "{age}");
        assert!(stood(YearsBp(age), b.0, b.1), "{age}");
    }
    assert!(!stood(YearsBp(20_000.0), b.0, b.1));
}
