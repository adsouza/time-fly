//! Dated crossing alignments missing from the regional rail and streetcar exports, drawn
//! through the tile decoder, clipping, track fitting and clearance reservations. The table and
//! its dates are the core's ([`timefly_core::transport::historical`]).
use super::{Build, BuildConfig, Cell, DVec2, RegionGrid};
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::historical::routes;

pub fn collect(
    build: &mut Build,
    grid: &RegionGrid,
    center: DVec2,
    year: CalendarYear,
    cell: Cell,
    config: &BuildConfig,
) {
    if year == CalendarYear::PRESENT || build.crossings.is_empty() {
        return;
    }
    for route in routes() {
        if route.runs(cell.tile * 2500 + cell.slot, year)
            && build
                .crossings
                .iter()
                .any(|c| c.site.entry.id == route.bridge)
        {
            if route.tram {
                build.collect::<true>(grid, center, year, cell, &route.records(), &[], config);
            } else {
                build.collect::<false>(grid, center, year, cell, &route.records(), &[], config);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_surveys_lie_in_a_rail_cell_beside_their_bridge() {
        let sites = timefly_core::landmarks::table::shipped();
        for r in routes() {
            let site = sites.entries.iter().find(|e| e.id == r.bridge).unwrap();
            let [lat, lon] = site.anchor;
            assert!(
                super::super::nearby(lat, lon, 2000.)
                    .iter()
                    .any(|cell| cell.tile * 2500 + cell.slot == r.cell),
                "{} has no local rail cell",
                site.id
            );
        }
    }
}
