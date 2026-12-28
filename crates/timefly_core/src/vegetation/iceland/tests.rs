use super::*;
use crate::deep_time::CalendarYear;
use crate::geo::latlon_to_geo;

fn age(year: i32) -> YearsBp {
    CalendarYear(year).age()
}

fn dir(lat: f64, lon: f64) -> RenderDir {
    geo_to_render(latlon_to_geo(lat, lon))
}

/// Even steps over the island's lowlands' latitudes and longitudes, with each step's area (km²).
fn places() -> impl Iterator<Item = (f64, f64, f64)> {
    let (n, step) = (175, 0.02);
    (0..n).flat_map(move |r| {
        let lat = LAT[0] + (f64::from(r) + 0.5) * step;
        (0..570).map(move |c| {
            let km2 = (step * 111.195_f64).powi(2) * lat.to_radians().cos();
            (lat, LON[0] + (f64::from(c) + 0.5) * step, km2)
        })
    })
}

/// The share of low ground wooded, and the wood's needleleaved share, over the whole box.
fn woods(year: i32) -> (f64, f64) {
    let (mut wood, mut needle, mut all) = (0.0, 0.0, 0.0);
    for (lat, lon, km2) in places() {
        let f = forest(age(year), lat, lon, 0.0).expect("in the box");
        let share = f.cover / CLOSED_COVER;
        wood += share * km2;
        needle += share * f.needle * km2;
        all += km2;
    }
    (wood / all, needle / f64::max(wood, 1e-9))
}

/// The woods' share of the low ground follows the dated areas: most of it before the
/// settlement, about a tenth by 1300, none before birch arrived.
#[test]
fn the_woods_take_their_dated_share_of_the_low_ground() {
    assert_eq!(woods(-9000).0, 0.0);
    for (year, km2) in [(-3000, 25_000.0), (800, 25_000.0), (1077, 9_000.0)] {
        let share = woods(year).0;
        let want = (km2 - 1_200.0) / BIRCH_LAND_KM2;
        assert!((share - want).abs() < 0.05, "{year}: {share} for {want}");
    }
    let shares: Vec<f64> = [800, 1026, 1300, 1700, 1857].map(|y| woods(y).0).to_vec();
    assert!(shares.is_sorted_by(|a, b| a > b), "{shares:?}");
}

/// Today's woods are the satellites' cover brought to the forest service's 2,000 km², and there
/// were fewer in 1950.
#[test]
fn todays_woods_cover_two_thousand_square_kilometres() {
    let area = |year| {
        places()
            .map(|(lat, lon, km2)| {
                forest(age(year), lat, lon, 0.0).unwrap().cover / CLOSED_COVER * km2
            })
            .sum::<f64>()
    };
    let (now, before) = (area(2026), area(1950));
    assert!((1_700.0..2_300.0).contains(&now), "{now}");
    assert!((1_000.0..1_400.0).contains(&before), "{before}");
}

/// The conifers are plantations: none before the 1950s, about a seventh of today's woods.
#[test]
fn conifers_are_only_planted_lately() {
    for year in [-3000, 800, 1300, 1776, 1929, 1950] {
        assert_eq!(woods(year).1, 0.0, "{year}");
    }
    let (then, now) = (woods(1991).1, woods(2026).1);
    assert!((0.005..0.09).contains(&then), "{then}");
    assert!((0.05..0.25).contains(&now), "{now}");
}

/// Birch keeps to the lowlands and stands in patches: clear ground and closed wood within a
/// few kilometres, and a patch that stands late stood in every century before.
#[test]
fn the_old_woods_are_shrinking_patches_below_the_birch_line() {
    let cover = |year, lat, lon, h| forest(age(year), lat, lon, h).unwrap().cover;
    let (mut open, mut closed) = (0, 0);
    for k in 0..200 {
        let (lat, lon) = (65.55, -19.6 + 0.005 * f64::from(k));
        let high = today(lat, lon).cover * 1_200.0 / MAP_COVER_KM2 * CLOSED_COVER;
        assert!((cover(800, lat, lon, 900.0) - high).abs() < 1e-9);
        let by_year = [800, 1026, 1300, 1776].map(|y| cover(y, lat, lon, 20.0));
        assert!(by_year.is_sorted_by(|a, b| a >= b), "{by_year:?}");
        open += u32::from(by_year[1] < 0.1 * CLOSED_COVER);
        closed += u32::from(by_year[1] > 0.9 * CLOSED_COVER);
    }
    assert!(open > 20 && closed > 10, "{open} {closed}");
}

/// Most birch is scrub; the settlers found taller woods than the grazed remnants of 1776.
#[test]
fn birch_is_low_and_was_taller_before_the_sheep() {
    let mean = |year| {
        let (sum, n) = places()
            .step_by(37)
            .fold((0.0, 0), |(s, n), (lat, lon, _)| {
                let h = stand_height_m(PlantKind::BroadleafTree, age(year), lat, lon);
                assert!((1.8..=11.0).contains(&h), "{h}");
                (s + f64::from(h), n + 1)
            });
        sum / f64::from(n)
    };
    let (before, after) = (mean(800), mean(1776));
    assert!((3.5..6.5).contains(&before), "{before}");
    assert!((1.8..2.5).contains(&after), "{after}");
    let spruce = |y| stand_height_m(PlantKind::ConiferTree, age(y), 65.65, -19.45);
    assert!(spruce(1974) < 5.0 && spruce(2026) == 12.0);
}

/// The rule is the island's alone, and the birch age's.
#[test]
fn only_iceland_and_only_since_the_pines() {
    let akureyri = dir(65.68, -18.1);
    assert!(holds(YearsBp(0.0), akureyri) && holds(YearsBp(1.0e6), akureyri));
    assert!(!holds(YearsBp(5.0e6), akureyri));
    for (lat, lon) in [(62.0, -7.0), (65.6, -37.6), (60.2, -1.2), (70.5, -22.0)] {
        assert!(!holds(YearsBp(0.0), dir(lat, lon)));
        assert!(!region_holds(YearsBp(0.0), dir(lat, lon)));
        assert_eq!(forest(YearsBp(0.0), lat, lon, 10.0), None);
    }
    assert!(region_holds(YearsBp(0.0), dir(67.0, -26.0)));
    assert_eq!(forest(YearsBp(3.0e5), 65.68, -18.1, 10.0), None);
    assert_eq!(
        forest(YearsBp(21_000.0), 65.68, -18.1, 10.0),
        Some(Forest::default())
    );
}

/// From afar the settlers' Iceland is green with broadleaved lowland woods, today's is open.
#[test]
fn the_globe_paints_no_dark_forest_over_iceland() {
    let (south, wet) = (dir(63.8, -20.5), BiomeClass::TemperateRainforest);
    let afar = |year, h| from_afar(age(year), south, |_| h, wet);
    assert_eq!(afar(800, 50.0), BiomeClass::TemperateBroadleaf);
    assert_eq!(afar(800, 500.0), BiomeClass::Tundra);
    assert_eq!(afar(2026, 50.0), BiomeClass::Tundra);
    let now = YearsBp(0.0);
    assert_eq!(from_afar(now, dir(57.0, -5.0), |_| 50.0, wet), wet);
    assert_eq!(
        from_afar(now, south, |_| 50.0, BiomeClass::Steppe),
        BiomeClass::Steppe
    );
}

#[test]
fn patches_take_up_the_share_they_are_given() {
    for share in [0.0, 0.01, 0.05, 0.1, 0.4, 0.86, 0.97, 1.0] {
        let ranks = (0..10_000).map(|k| (f64::from(k) + 0.5) / 1e4);
        let mean = ranks.map(|r| in_patches(share, r)).sum::<f64>() / 1e4;
        assert!((mean - share).abs() < 1e-3, "{share}: {mean}");
    }
}

#[test]
fn a_table_is_straight_between_its_rows_and_level_past_them() {
    let rows = [(0.0, 1.0), (10.0, 3.0)];
    for (year, value) in [
        (-5.0, 1.0),
        (0.0, 1.0),
        (5.0, 2.0),
        (10.0, 3.0),
        (99.0, 3.0),
    ] {
        assert_eq!(at_year(&rows, YearCe(year)), value);
    }
    assert_eq!(at_year(&[], YearCe(1.0)), 0.0);
}
