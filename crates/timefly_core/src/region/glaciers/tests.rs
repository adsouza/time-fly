use super::*;

fn at_year(year: i32, lat: f64, lon: f64) -> GlacierIce {
    ice(YearsBp::of_year(year), lat, lon, 0.0)
}

/// The ice (km²) between two corners `[south, west, north, east]` (degrees) in `year`.
fn area_km2([s, w, n, e]: [f64; 4], year: i32) -> f64 {
    // Half a cell, so the lines between cells count.
    let step = 0.5 / map().per_deg as f64;
    let (rows, cols) = (((n - s) / step) as u32, ((e - w) / step) as u32);
    (0..rows)
        .map(|j| {
            let lat = s + (f64::from(j) + 0.5) * step;
            let cell = (step * 111.2).powi(2) * lat.to_radians().cos();
            let held = (0..cols)
                .filter(|&i| at_year(year, lat, w + (f64::from(i) + 0.5) * step).share > 0.5)
                .count();
            held as f64 * cell
        })
        .sum()
}

#[test]
fn the_map_holds_the_great_glaciers() {
    for (place, lat, lon) in [
        ("the Great Aletsch", 46.44, 8.07),
        ("Vatnajökull", 64.4, -16.8),
        ("the Malaspina", 59.9, -140.5),
        ("the Baltoro", 35.74, 76.4),
        ("the Perito Moreno", -50.52, -73.15),
        ("Austfonna", 79.8, 24.0),
        ("Jostedalsbreen", 61.68, 7.0),
        ("the Tasman", -43.55, 170.25),
    ] {
        assert!(at_year(2000, lat, lon).share > 0.9, "{place}");
    }
    for (place, lat, lon) in [
        ("Bern", 46.95, 7.45),
        ("Reykjavík", 64.14, -21.9),
        ("Denver", 39.74, -104.99),
        ("Skardu", 35.3, 75.63),
        ("the North Atlantic", 50.0, -30.0),
    ] {
        assert_eq!(at_year(1850, lat, lon), GlacierIce::default(), "{place}");
    }
}

/// The Aletsch is bare at its tongue and under old snow at the Konkordiaplatz's feeders.
#[test]
fn tongues_are_bare_and_the_heights_snowy() {
    let tongue = at_year(2000, 46.425, 8.062);
    assert!(tongue.share > 0.9 && tongue.snow < 0.1, "{tongue:?}");
    let firn = at_year(2000, 46.54, 8.02);
    assert!(firn.share > 0.9 && firn.snow > 0.9, "{firn:?}");
    assert_eq!(tongue.ice_byte(255), BARE_ICE);
    assert_eq!(firn.ice_byte(0), 255);
}

/// The Alps' ice follows its surveys (Zemp et al. 2007, Paul et al. 2020).
#[test]
fn the_alps_ice_shrinks_as_surveyed() {
    let alps = [44.0, 5.5, 47.6, 14.0];
    let today = area_km2(alps, 2000);
    for (year, surveyed) in [(1850, 4_474.0), (1975, 2_909.0), (2015, 1_806.0)] {
        let (drawn, surveyed) = (area_km2(alps, year) / today, surveyed / 2_272.0);
        assert!(
            (drawn / surveyed - 1.0).abs() < 0.1,
            "{year}: {drawn} for {surveyed}"
        );
    }
}

#[test]
fn ice_ages_swell_the_glaciers_and_old_worlds_have_none() {
    // Off the Aletsch's side, 300 m from today's ice.
    let side = (0..200)
        .map(|k| (46.42, 8.075 + f64::from(k) * 1e-4))
        .find(|&(lat, lon)| mapped(lat, lon).is_some_and(|(d, _)| d < -300.0))
        .unwrap();
    let share = |age: f64, sea| ice(YearsBp(age), side.0, side.1, sea).share;
    assert_eq!(share(26.0, 0.0), 0.0);
    assert!(share(20_000.0, -120.0) > 0.9);
    assert_eq!(share(125_000.0, 5.0), 0.0);
    assert_eq!(ice(YearsBp(3.0e6), 46.44, 8.07, 0.0), GlacierIce::default());
}

/// The middle Holocene's glaciers were smaller than today's in the north and not in the south.
#[test]
fn the_shift_runs_by_year_and_hemisphere() {
    let at = |year, lat| edge_shift_m(YearsBp::of_year(year), lat, 0.0);
    assert!(at(-5_000, 60.0) < at(2000, 60.0) && at(-5_000, -44.0) > at(2000, -44.0));
    assert_eq!((at(1700, 46.0), at(2000, 46.0)), (170.0, 0.0));
    assert!((at(1988, 46.0) - 24.0).abs() < 1e-9);
    assert_eq!(at(2026, 46.0), at(2015, 46.0));
    assert!(EDGE_SHIFT_M.is_sorted_by(|a, b| a.0 < b.0));
}

/// The deposit byte keeps the ice's share in quarters, and only ice that covers half the ground
/// keeps what stands on the land away.
#[test]
fn the_deposit_byte_holds_the_share() {
    let byte = |share| GlacierIce { share, snow: 0.0 }.surface();
    assert_eq!(byte(0.0), VolcanicSurface::default());
    assert_eq!(byte(0.1), VolcanicSurface::default());
    for (share, missing) in [(1.0, 0), (0.75, 1), (0.5, 2), (0.25, 3)] {
        let b = byte(share);
        assert_eq!((b.0 & 7, (b.0 >> 3) & 3), (Deposit::Ice as u8, missing));
        assert_eq!(b.excluded(), share >= 0.5);
        assert_eq!(b.plant_factor(), 0.0);
    }
    // A volcano's own ice is the whole texel's.
    assert_eq!(byte(1.0), Deposit::Ice.pack(0.0, false, false));
}

#[test]
fn bare_ice_keeps_plants_and_boulders_off_without_looking_like_snow() {
    let share = f32::from(BARE_ICE) / 255.0;
    assert!(share > crate::vegetation::params::MAX_ICE && share < 0.35);
}

/// ICE-6G's ice stands for the two ice sheets alone once the others have melted.
#[test]
fn only_the_ice_sheets_keep_their_coarse_ice() {
    let share = |years, lat, lon| ice_sheet_share(YearsBp(years), lat, lon);
    for (place, lat, lon) in [
        ("Summit", 72.6, -38.5),
        ("Qaanaaq", 77.5, -69.2),
        ("Peary Land", 82.5, -40.0),
        ("Cape Farewell", 60.0, -44.0),
        ("Vostok", -78.5, 106.8),
    ] {
        assert_eq!(share(0.0, lat, lon), 1.0, "{place}");
    }
    for (place, lat, lon) in [
        ("the Agassiz ice cap", 80.3, -75.0),
        ("the Barnes ice cap", 70.0, -73.0),
        ("Vatnajökull", 64.4, -16.8),
        ("Svalbard", 79.0, 17.0),
        ("the Malaspina", 59.9, -140.5),
    ] {
        assert_eq!(share(0.0, lat, lon), 0.0, "{place}");
        assert_eq!(share(8_000.0, lat, lon), 1.0, "{place}");
    }
}

/// An ice sheet over a mapped glacier keeps its white; beside one, the glacier keeps its own.
#[test]
fn a_sheet_whitens_the_glaciers_under_it() {
    let tongue = GlacierIce {
        share: 1.0,
        snow: 0.0,
    };
    assert_eq!(tongue.under_sheet(1.0).ice_byte(0), 255);
    assert_eq!(tongue.under_sheet(0.4), tongue);
}
