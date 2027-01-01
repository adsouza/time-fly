//! The streets that carts, carriages and cars without drivers drive ([`timefly_core::transport::buses::laid`]): those
//! the roads draw, and, in the towns whose streets no map shows, the main streets round each
//! district of houses, which are only painted on the ground.
use crate::buses::lands::local_at;
use crate::prelude::*;
use crate::tile_types::{SettlementSource, SettlementTileKey};
use timefly_core::deep_time::YearCe;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::settlement::city::fabric::{DISTRICT_CELLS, district_grain, kerbed};
use timefly_core::settlement::city::replanned::todays_plan;
use timefly_core::settlement::city::street_detail::{gap_sidewalk_m, sidewalks_in};
use timefly_core::settlement::city::{FabricDistrict, in_building_window};
use timefly_core::settlement::{Site, SiteOrigin};
use timefly_core::transport::buses::laid::Way;

/// The narrowest street (m, half of it) in which two carts pass each other.
const PASSING_M: f64 = 2.5;

/// Whether anything drove the streets about the tile `key` in its year, as they are drawn.
pub fn driven_in(source: &SettlementSource, key: SettlementTileKey) -> bool {
    let rect = key.rect();
    let middle = DVec2::from(rect.min_m) + rect.size_m * 0.5;
    let geo = render_to_geo(source.grid.spec.frame().local_to_dir(middle.x, middle.y));
    local_at(geo, source.grid.spec.snapshot.year()).is_some()
}

/// A street of the roads, where it is wide enough.
pub fn way(ends: [DVec2; 2], half_m: f64, one_way: Option<bool>) -> Option<Way> {
    let [a, b] = ends;
    (half_m >= PASSING_M && a.distance(b) > 0.05).then(|| Way {
        ends: if one_way == Some(false) {
            [b, a]
        } else {
            [a, b]
        },
        half_m: half_m as f32,
        one_way: one_way.is_some(),
        painted: false,
    })
}

/// Whether the streets of `site` are made up: a city's district laid out in `year` as no map
/// shows it, or whose streets today's survey leaves out.
pub fn made_up(site: &Site, year: YearCe) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
    laid_in_blocks(site).is_some() && !(todays_plan(lat, lon, year) && in_building_window(lat, lon))
}

fn laid_in_blocks(site: &Site) -> Option<FabricDistrict> {
    match site.origin {
        SiteOrigin::Fabric(d) if !d.homesteads && d.temple.is_none() && d.bazaars == 0 => Some(d),
        _ => None,
    }
}

/// The main streets round a district in `year`, along the outer sides of its built cells and
/// between their sidewalks, `carry` taking a point of its site into the region.
pub fn main_streets(
    site: &Site,
    year: YearCe,
    carry: impl Fn([f64; 2]) -> Option<DVec2>,
) -> Vec<Way> {
    let Some(d) = laid_in_blocks(site) else {
        return Vec::new();
    };
    let main_m = district_grain(d, site).main_m;
    let walked = sidewalks_in(year) && kerbed(d.main, true);
    let sidewalk_m = walked.then(|| gap_sidewalk_m(main_m)).flatten();
    let half_m = main_m / 2.0 - sidewalk_m.unwrap_or(0.0);
    let (s, c) = f64::from(d.turn).sin_cos();
    let (cell, side) = (f64::from(d.cell_m), d.side_m() / 2.0);
    let corner = |[i, j]: [i64; 2]| {
        let (u, v) = (i as f64 * cell - side, j as f64 * cell - side);
        carry([u * c + v * s, -u * s + v * c])
    };
    let n = i64::from(DISTRICT_CELLS);
    let built = (0..n * n)
        .map(|k| [k % n, k / n])
        .filter(|&[i, j]| d.built(i, j));
    let sides = built.flat_map(|[i, j]| {
        [
            ([i, j - 1], [[i, j], [i + 1, j]]),
            ([i, j + 1], [[i, j + 1], [i + 1, j + 1]]),
            ([i - 1, j], [[i, j], [i, j + 1]]),
            ([i + 1, j], [[i + 1, j], [i + 1, j + 1]]),
        ]
    });
    sides
        .filter(|&([i, j], _)| !d.built(i, j))
        .filter_map(|(_, [a, b])| way([corner(a)?, corner(b)?], half_m, None))
        .map(|w| Way { painted: true, ..w })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::flat_source_in;
    use crate::tiles::{needed_settlement_tiles, place_settlement_tile};
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::transport::buses::Network;

    /// The made-up streets noted in the middle of a town.
    fn noted(lat: f64, lon: f64, year: i32) -> Vec<Way> {
        let source = flat_source_in(lat, lon, 1_100., CalendarYear(year));
        let tile = place_settlement_tile(&source, SettlementTileKey { ix: 0, iz: 0 });
        let ways = tile.survey.ways.iter();
        ways.filter(|w| w.painted).copied().collect()
    }

    /// San José's streets are in no survey, in any year: its ox carts had no street in 1929.
    #[test]
    fn carts_drive_the_made_up_streets_of_a_town_with_no_survey() {
        for year in [1776, 1857, 1929] {
            let made_up = noted(9.9333, -84.0833, year);
            assert!(made_up.len() > 10, "{year}: {}", made_up.len());
            // They keep off the sidewalks once there are any.
            let wide = made_up.iter().all(|w| w.half_m > 5.0);
            let narrow = made_up.iter().all(|w| w.half_m < 5.0);
            assert_eq!([wide, narrow], [year < 1850, year > 1850], "{year}");
        }
        assert_eq!(noted(-1.286, 36.817, 1950), [], "Nairobi had no carts");
        assert_eq!(noted(39.9, 116.39, 1900), [], "Beijing is surveyed");
    }

    /// People ride them too, by both kerbs, once they had bicycles.
    #[test]
    fn people_ride_the_made_up_streets() {
        let rides = |year| {
            let source = flat_source_in(9.9333, -84.0833, 1_100., CalendarYear(year));
            let tile = place_settlement_tile(&source, SettlementTileKey { ix: 0, iz: 0 });
            let painted = tile.survey.ways.iter().filter(|w| w.painted).count();
            (tile.survey.rides.to_vec(), painted)
        };
        assert_eq!(rides(1857).0, []);
        let (rides, ways) = rides(1929);
        assert_eq!(rides.len(), 2 * ways);
        assert!(rides.iter().all(|lane| lane.street));
    }

    /// The streets round a small town's few built cells close into rings: along the sides of its
    /// districts alone they did not, and carts had nowhere to drive in Munich in 1655.
    #[test]
    fn a_small_towns_streets_lead_round_it() {
        const ABOUT_M: f64 = 800.0;
        let source = flat_source_in(48.14, 11.58, 500., CalendarYear(1655));
        let tiles = needed_settlement_tiles(DVec2::ZERO, ABOUT_M);
        let ways: Vec<Way> = tiles
            .into_iter()
            .flat_map(|(key, _)| place_settlement_tile(&source, key).survey.ways.to_vec())
            .collect();
        let basis = source.grid.spec.frame().basis();
        let net = Network::laid(&ways, &basis, (DVec2::ZERO, 2.0 * ABOUT_M), false);
        let runs = net.near(48.14, 11.58, 2.0 * ABOUT_M);
        let length_m: f64 = runs.iter().map(|&r| net.length_m(r)).sum();
        assert!(length_m > 2_000.0, "{length_m}");
    }
}
