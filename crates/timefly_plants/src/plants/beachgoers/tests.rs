use bevy::math::DVec2;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::{biome::BiomeClass, grid::SURFACE_SHORE};
use timefly_core::terrain::{LodSettings, blended_height_m, drawn_ground_m};
use timefly_core::vegetation::continent::Continent;
use timefly_core::vegetation::place::fixtures::grid_with;
use timefly_people::bathers::{Act, Bather};

use super::shore::Party;
use super::*;
use timefly_plant_models::beach::things::What;

/// A beach that falls to the sea along `x`, its waterline at 0.
fn beach(lat: f64, lon: f64, biome: BiomeClass) -> RegionGrid {
    let at = geo_to_render(latlon_to_geo(lat, lon));
    let fall = |x: f64, _| (-x / 30.0) as f32;
    let mut grid = grid_with(at, YearsBp(0.0), biome, Continent::Americas, 0, fall);
    for f in [&mut grid.inner, &mut grid.apron] {
        f.water_level_m_mut().fill(0.0);
        for s in f.surface_mut() {
            (s[2], s[3]) = (0, SURFACE_SHORE);
        }
        for e in f.ecology_mut() {
            e[3] = 0;
        }
    }
    grid
}

/// Everyone on 300 m of `grid`'s shore, with a town this far (m) away.
fn crowd(grid: &RegionGrid, town_m: f64) -> Vec<Party> {
    let shore = Shore {
        grid,
        settings: &LodSettings::region(),
        near_town: Box::new(|_, far| far >= town_m),
        taken: Box::new(|_| Some(false)),
    };
    let cells = (-3..3).flat_map(|z| (-3..3).map(move |x| IVec2::new(x, z)));
    cells.map(|cell| shore.people(cell).unwrap()).collect()
}

fn count(parties: &[Party]) -> usize {
    parties.iter().map(|p| p.bathers.len()).sum()
}

const RIO: (f64, f64, BiomeClass) = (-22.97, -43.18, BiomeClass::TropicalRainforest);

/// People lie on dry sand, and stand on the floor of the sea with their heads out of it.
#[test]
fn everyone_is_where_they_can_be() {
    let grid = beach(RIO.0, RIO.1, RIO.2);
    let ground = |p: DVec2| drawn_ground_m(&grid, &LodSettings::region(), p.x, p.y, 0);
    let parties = crowd(&grid, 100.0);
    let (mut wet, mut dry) = (0, 0);
    let mut all: Vec<Vec3> = Vec::new();
    for party in &parties {
        for Bather { at, act, .. } in &party.bathers {
            let p = party.at.xz() + at.as_dvec3().xz();
            let deep = at.y - ground(p);
            match *act {
                Act::Bask => {
                    dry += 1;
                    assert!((0.0..0.06).contains(&deep) && at.y > 0.1, "{at} {deep}");
                }
                Act::Stand { deep: said } | Act::Splash { deep: said } => {
                    wet += usize::from(said > 0.0);
                    assert!((said - deep).abs() < 0.01 && said < 1.4, "{said} {deep}");
                }
                Act::Round { .. } | Act::Float | Act::Tread => {
                    wet += 1;
                    assert!(deep > 1.25 && deep < 3.0, "{deep}");
                }
                other => panic!("nobody does {other:?} at a beach"),
            }
            let here = (party.at + at.as_dvec3()).as_vec3();
            assert!(all.iter().all(|q| q.distance(here) > 0.7), "{here}");
            all.push(here);
        }
    }
    assert!(wet > 30 && dry > 40, "{wet} in the sea, {dry} on the sand");
}

#[test]
fn towels_lie_on_the_sand() {
    let grid = beach(RIO.0, RIO.1, RIO.2);
    let parties = crowd(&grid, 100.0);
    let props = || (parties.iter()).flat_map(|p| p.props.iter().map(|one| (p.at, one)));
    let many = |what| props().filter(|(_, one)| one.what == what).count();
    let kinds = [What::Towel, What::Umbrella, What::Bag].map(many);
    assert!(kinds[0] > 50 && kinds[1] > 10 && kinds[2] > 10, "{kinds:?}");
    for (at, towel) in props().filter(|(_, one)| one.what == What::Towel) {
        for end in [Vec3::X, Vec3::NEG_X, 0.4 * Vec3::Z, 0.4 * Vec3::NEG_Z] {
            let p = at + (towel.at + towel.turn * end).as_dvec3();
            let over = p.y as f32 - blended_height_m(&grid, p.x, p.z);
            assert!((-0.03..0.07).contains(&over), "{over} m over the sand");
        }
    }
    assert!(parties.iter().any(|p| things::mesh(&p.props).is_some()));
}

/// More come the nearer a town is, and nobody where there is none, where it is cold, or where the
/// custom is another.
#[test]
fn people_come_from_towns_to_warm_beaches() {
    let grid = beach(RIO.0, RIO.1, RIO.2);
    let [near, far, none] = [100.0, 800.0, 5_000.0].map(|m| count(&crowd(&grid, m)));
    assert!(
        near > 2 * far && far > 10 && none == 0,
        "{near} {far} {none}"
    );
    let cold = beach(65.0, 25.4, BiomeClass::Boreal);
    assert_eq!(count(&crowd(&cold, 100.0)), 0);
    let bathed = |lat, lon| count(&crowd(&beach(lat, lon, BiomeClass::HotDesert), 100.0)) > 0;
    let modest = [(21.5, 39.1), (24.8, 67.0), (13.05, 80.28)];
    let easy = [(40.57, -73.98), (32.08, 34.76), (25.2, 55.25), (15.0, 73.9)];
    assert_eq!(modest.map(|(lat, lon)| bathed(lat, lon)), [false; 3]);
    assert_eq!(easy.map(|(lat, lon)| bathed(lat, lon)), [true; 4]);
}

#[test]
fn the_nearest_squares_come_first() {
    let at = IVec2::new(4, -9);
    let all = round(at);
    assert_eq!(all[0], at);
    assert_eq!(all.len(), (2 * REACH_CELLS as usize + 1).pow(2));
}
