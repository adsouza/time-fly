use super::*;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::settlement::layout::layout;
use crate::settlement::{KitId, Setting, SiteOrigin, Style, documented};

fn town(buildings: u32, seed: u32) -> Site {
    Site {
        origin: SiteOrigin::Documented(0),
        tier: Tier::MarketTown,
        kit: KitId(0),
        centre: geo_to_render(latlon_to_geo(38.2, -119.0)),
        seed,
        buildings,
        city: false,
        farming: false,
        platform_top_m: None,
        setting: Setting::OPEN,
        style: Style::Frontier,
        room_m: None,
    }
}

fn count(l: &Layout, d: Design) -> usize {
    l.buildings.iter().filter(|b| b.form == d.form()).count()
}

/// Whether two rectangles overlap (separating axes).
fn meet(a: &OrientedRect, b: &OrientedRect) -> bool {
    let apart = |p: &OrientedRect, q: &OrientedRect| {
        let own = q.corners().map(|[x, z]| p.to_local(x, z));
        (0..2).any(|k| {
            own.iter().all(|c| c[k] > p.half[k] - 1e-6)
                || own.iter().all(|c| c[k] < -p.half[k] + 1e-6)
        })
    };
    !apart(a, b) && !apart(b, a)
}

#[test]
fn every_town_has_a_saloon_a_hotel_two_liveries_and_a_church() {
    for (n, seed) in [(40, 1), (60, 2), (105, 3), (180, 4), (270, 5), (300, 6)] {
        let l = layout(&town(n, seed));
        assert!(count(&l, Design::Saloon) >= 1, "{n}");
        assert!(count(&l, Design::FrontierHotel) >= 1, "{n}");
        assert_eq!(count(&l, Design::Livery), 2, "{n}");
        assert_eq!(count(&l, Design::Chapel), 1, "{n}");
        assert!(count(&l, Design::HitchingRail) >= 2, "{n}");
        assert!(count(&l, Design::FalseFront) >= 2, "{n}");
        let built = l.buildings.len() - count(&l, Design::HitchingRail);
        // All but the lots left empty.
        assert!(
            built <= n as usize && built as f64 > 0.75 * f64::from(n),
            "{n}: {built}"
        );
    }
}

#[test]
fn nothing_overlaps_and_the_fronts_face_the_street() {
    for seed in 0..12 {
        let site = town(60 + 25 * seed, seed);
        let l = layout(&site);
        for (i, a) in l.buildings.iter().enumerate() {
            for b in &l.buildings[i + 1..] {
                assert!(!meet(&a.footprint, &b.footprint), "{seed}: {a:?} {b:?}");
            }
        }
        let [p, q] = [l.paths[0].points[0], l.paths[0].points[1]];
        let long = (q[0] - p[0]).hypot(q[1] - p[1]);
        let along = [(q[0] - p[0]) / long, (q[1] - p[1]) / long];
        for b in &l.buildings {
            let Some(lot) = Design::from_form(b.form).and_then(FrontierLot::of) else {
                continue;
            };
            assert_eq!(b.height_m, lot.height_m);
            // A step out of the front, along the building's own +z, comes nearer the street.
            let (s, c) = b.footprint.yaw.sin_cos();
            let off = |[x, z]: [f64; 2]| ((x - p[0]) * along[1] - (z - p[1]) * along[0]).abs();
            let [x, z] = b.footprint.centre;
            assert!(off([x + s, z + c]) < off([x, z]) - 0.99);
            // The boardwalk's edge lies on the street's.
            assert!((off([x, z]) - lot.depth_m / 2.0 - STREET_M / 2.0).abs() < 1e-6);
        }
    }
}

#[test]
fn the_west_holds_from_its_gold_rush_to_its_brick() {
    let at = |lat, lon, year: i32| {
        holds(
            latlon_to_geo(lat, lon),
            YearsBp::of_year(year),
            Tier::MarketTown,
        )
    };
    assert!(at(38.7, -120.6, 1857), "the Mother Lode");
    assert!(at(38.7, -120.6, 1900));
    assert!(at(39.0, -100.0, 1900), "Kansas");
    assert!(at(46.0, -110.0, 1900), "Montana");
    assert!(!at(39.0, -100.0, 1857), "the Plains peoples'");
    assert!(!at(39.0, -100.0, 1929), "brick by then");
    assert!(!at(38.7, -120.6, 1820));
    assert!(!at(39.0, -90.0, 1900), "Illinois");
    assert!(!at(51.0, -110.0, 1900), "Alberta");
    assert!(!at(28.0, -106.0, 1900), "Chihuahua");
    assert!(!at(35.7, -105.9, 1900), "Santa Fe");
    assert!(!holds(
        latlon_to_geo(39.0, -100.0),
        YearsBp::of_year(1900),
        Tier::Village
    ));
}

#[test]
fn the_real_towns_stand_in_their_years() {
    let shipped = documented::curated_sites();
    let towns: Vec<_> = shipped.iter().filter(|s| s.culture == CULTURE).collect();
    assert!(towns.len() > 50);
    let stands = |name: &str, year: i32| {
        towns
            .iter()
            .any(|s| s.name == name && s.occupied(YearsBp::of_year(year)))
    };
    assert!(stands("Columbia", 1857) && !stands("Columbia", 1900));
    for name in ["Tombstone", "Deadwood", "Dodge City", "Bodie"] {
        assert!(
            !stands(name, 1857) && stands(name, 1900) && !stands(name, 1929),
            "{name}"
        );
    }
    let count = |year: i32| {
        towns
            .iter()
            .filter(|s| s.occupied(YearsBp::of_year(year)))
            .count()
    };
    assert!(
        count(1857) >= 15 && count(1900) >= 45,
        "{} {}",
        count(1857),
        count(1900)
    );
    assert!(
        towns.iter().all(|s| s.tier() == Tier::MarketTown),
        "none a city"
    );
}

/// Two towns of one name would have one plan: the plan's seed is the name's.
#[test]
fn no_two_towns_share_a_name() {
    let shipped = documented::curated_sites();
    let towns = shipped.iter().filter(|s| s.culture == CULTURE);
    let mut names: Vec<_> = towns.map(|s| s.name.clone()).collect();
    names.sort();
    let all = names.len();
    names.dedup();
    assert_eq!(names.len(), all);
}

#[test]
fn no_two_saloons_of_a_town_take_the_same_name() {
    let mut firsts = std::collections::HashSet::new();
    for seed in 0..200 {
        let site = town(300, seed);
        let count = count(&layout(&site), Design::Saloon) as u32;
        assert!(count < SALOON_NAMES, "{count}");
        // More of them than any town has, and looks at both ends of the range.
        let looks = (0..SALOON_NAMES).map(|n| {
            let own = [n * 7, u32::MAX - n][n as usize % 2];
            let look = saloon_look(&site, n, own);
            assert!(look.abs_diff(own) < 2 * SALOON_NAMES);
            look % SALOON_NAMES
        });
        let names: Vec<u32> = looks.collect();
        firsts.insert(names[0]);
        let names: std::collections::HashSet<u32> = names.into_iter().collect();
        assert_eq!(names.len(), SALOON_NAMES as usize);
    }
    assert!(firsts.len() > 35, "towns start all over the list");
}
