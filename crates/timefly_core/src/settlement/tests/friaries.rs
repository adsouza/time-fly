//! The Franciscan friaries in their towns' plans ([`crate::settlement::friaries`]).

use super::super::architecture::{Design, regional_layout};
use super::super::documented::shipped_sites;
use super::super::friaries::{FRIARY_HEIGHT_M, FRIARY_M};
use super::super::layout::MATERIAL_MONUMENT;
use super::*;

fn is_friary(b: &Building) -> bool {
    [Design::Friary, Design::Greyfriars]
        .map(Design::form)
        .contains(&b.form)
}

/// The site of the friary town nearest a place, as the game places it on open ground at `year`: none
/// where it lies in a recorded city's drawn ground.
fn town_at(lat: f64, lon: f64, year: i32) -> Option<Site> {
    let at = dir(lat, lon);
    let near = |s: &DocumentedSite| (geo_to_render(s.centre).0 - at.0).length();
    let (i, town) = shipped_sites()
        .iter()
        .enumerate()
        .filter(|(_, s)| s.friary_town.is_some())
        .min_by(|a, b| near(a.1).total_cmp(&near(b.1)))
        .unwrap();
    let grid = grid_at_age(
        geo_to_render(town.centre),
        BiomeClass::TemperateBroadleaf,
        0,
        |_| 20.,
        YearsBp::of_year(year),
    );
    let land = farmed(40.);
    let sites = sites_in(&inputs(&grid, &land, shipped_sites()), middle());
    sites
        .into_iter()
        .find(|s| s.origin == SiteOrigin::Documented(i))
}

/// Checks a friary's ground against the rest of its plan.
fn stands_clear(l: &Layout, name: &str) {
    for f in l.buildings.iter().filter(|b| is_friary(b)) {
        assert_eq!(f.footprint.half, FRIARY_M.map(|m| m / 2.));
        assert_eq!(f.height_m, FRIARY_HEIGHT_M);
        assert_eq!(f.material, MATERIAL_MONUMENT);
        for b in l.buildings.iter().filter(|b| !std::ptr::eq(*b, f)) {
            assert!(!overlap(&f.footprint, &b.footprint, 0.01), "{name}");
        }
        for p in l.paths.iter().filter(|p| p.width_m >= 2.) {
            for w in p.points.windows(2) {
                let mid = [0, 1].map(|k| 0.5 * (w[0][k] + w[1][k]));
                for q in [w[0], mid, w[1]] {
                    let [a, b] = f.footprint.to_local(q[0], q[1]);
                    let inside = a.abs() < FRIARY_M[0] / 2. - 1. && b.abs() < FRIARY_M[1] / 2. - 1.;
                    assert!(!inside, "{name}: a street runs through its friary");
                }
            }
        }
    }
}

#[test]
fn a_market_town_holds_its_friary_for_as_long_as_it_was_open() {
    // Lichfield (1291-1538) and Assisi's neighbour Gubbio.
    for (name, lat, lon, open, shut, design) in [
        ("Lichfield", 52.68, -1.83, 1400, 1600, Design::Greyfriars),
        ("Gubbio", 43.35, 12.57, 1500, 1890, Design::Friary),
    ] {
        let site = town_at(lat, lon, open).unwrap();
        assert!(site.tier >= Tier::Village, "{name}: {:?}", site.tier);
        let then = regional_layout(&site, YearsBp::of_year(open));
        let built: Vec<_> = then.buildings.iter().filter(|b| is_friary(b)).collect();
        assert!(!built.is_empty(), "{name}");
        assert!(built.iter().all(|b| b.form == design.form()), "{name}");
        stands_clear(&then, name);
        let later = regional_layout(&site, YearsBp::of_year(shut));
        assert!(!later.buildings.iter().any(is_friary), "{name}");
    }
}

/// Of a spread of the towns over Europe, nearly all have a plan with room for a friary.
#[test]
fn most_towns_have_room_for_a_friary() {
    let year = 1500;
    let (mut found, mut tried) = (0, 0);
    let towns = shipped_sites().iter().filter(|s| s.friary_town.is_some());
    for s in towns.step_by(60) {
        let (lat, lon) = crate::geo::geo_to_latlon(s.centre);
        if !s.occupied(YearsBp::of_year(year)) {
            continue;
        }
        // A town inside a recorded city's drawn ground is the city's own.
        let Some(site) = town_at(lat, lon, year) else {
            continue;
        };
        let l = regional_layout(&site, YearsBp::of_year(year));
        stands_clear(&l, &s.name);
        tried += 1;
        found += usize::from(l.buildings.iter().any(is_friary));
    }
    assert!(tried >= 15 && found * 10 >= tried * 7, "{found} of {tried}");
}

#[test]
fn a_citys_friary_stands_in_one_of_its_blocks() {
    let year = 1450;
    let age = YearsBp::of_year(year);
    let grid = grid_at_age(
        dir(43.77, 11.255),
        BiomeClass::Mediterranean,
        0,
        |_| 20.,
        age,
    );
    let land = farmed(40.);
    let tile = SiteTile {
        min_m: [-3_000.; 2],
        size_m: 6_000.,
    };
    let mut friaries = 0;
    for s in sites_in(&inputs(&grid, &land, shipped_sites()), tile) {
        if !matches!(s.origin, SiteOrigin::Fabric(_)) {
            continue;
        }
        let l = regional_layout(&s, age);
        stands_clear(&l, "Florence");
        friaries += l.buildings.iter().filter(|b| is_friary(b)).count();
    }
    assert!((1..=6).contains(&friaries), "{friaries}");
}
