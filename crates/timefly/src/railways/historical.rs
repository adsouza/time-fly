//! Dated crossing alignments missing from the regional rail and streetcar exports.
//! The source ledger is in data/landmarks/sites/bridge_routes/README.md.
use super::{Build, Cell, DVec2, PRESENT_YEAR_CE, TerrainScene};
use std::sync::LazyLock;
use timefly_core::deep_time::CalendarYear;

#[derive(serde::Deserialize)]
struct Route {
    bridge: String,
    cell: usize,
    start: u16,
    end: u16,
    tram: bool,
    edges: Vec<[i16; 4]>,
}

static ROUTES: LazyLock<Vec<Route>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/bridge_routes/rail.json"
    ))
    .expect("dated bridge tracks")
});

impl Route {
    fn active(&self, key: usize, year: CalendarYear) -> bool {
        self.cell == key && super::active(self.start, self.end, year)
    }

    // Reuse the tile decoder, clipping, track fitting and clearance reservations.
    // These records have geometry but no rolling stock classification.
    fn records(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(self.edges.len() * 12);
        for edge in &self.edges {
            for word in edge {
                data.extend(word.to_le_bytes());
            }
            data.extend(self.start.to_le_bytes());
            data.extend(self.end.to_le_bytes());
        }
        data
    }
}

pub(super) fn collect(
    build: &mut Build,
    scene: &TerrainScene,
    eye: DVec2,
    year: CalendarYear,
    cell: Cell,
) {
    if year == PRESENT_YEAR_CE || build.crossings.is_empty() {
        return;
    }
    for route in ROUTES.iter() {
        if route.active(cell.tile * 2500 + cell.slot, year)
            && build
                .crossings
                .iter()
                .any(|c| c.site.entry.id == route.bridge)
        {
            if route.tram {
                build.collect::<true>(scene, eye, year, cell, &route.records(), &[]);
            } else {
                build.collect::<false>(scene, eye, year, cell, &route.records(), &[]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keep_the_porto_trolleybus_years_free_of_deck_rails() {
        let modes = |year| {
            ROUTES
                .iter()
                .filter(|r| r.active(4765563, year))
                .map(|r| r.tram)
                .collect::<Vec<_>>()
        };
        assert!(modes(CalendarYear(1907)).is_empty());
        assert_eq!(modes(CalendarYear(1908)), [true]);
        assert_eq!(modes(CalendarYear(1958)), [true]);
        assert!(modes(CalendarYear(1959)).is_empty());
        assert!(modes(CalendarYear(2004)).is_empty());
        assert_eq!(modes(CalendarYear(2005)), [false]);
        assert!(modes(CalendarYear(2026)).is_empty());
    }

    #[test]
    fn track_surveys_are_bounded_to_their_own_cells_and_dates() {
        let sites = timefly_core::landmarks::table::shipped();
        for r in ROUTES.iter() {
            let site = sites.entries.iter().find(|e| e.id == r.bridge).unwrap();
            let [lat, lon] = site.anchor;
            assert!(
                super::super::nearby(lat, lon, 2000.)
                    .iter()
                    .any(|cell| cell.tile * 2500 + cell.slot == r.cell),
                "{} has no local rail cell",
                site.id
            );
            assert!(r.start > 0 && r.start < r.end && i32::from(r.end) <= PRESENT_YEAR_CE);
            assert!(!r.active(r.cell + 1, CalendarYear(i32::from(r.start))));
            assert!(!r.active(r.cell, CalendarYear(i32::from(r.start) - 1)));
            assert!(r.active(r.cell, CalendarYear(i32::from(r.start))));
            assert!(!r.active(r.cell, CalendarYear(i32::from(r.end))));
            assert!(!r.edges.is_empty());
            assert!(r.edges.iter().all(|e| e[..2] != e[2..]));
            let data = r.records();
            assert_eq!(data.len(), r.edges.len() * 12);
            for edge in data.as_chunks::<12>().0 {
                assert_eq!(&edge[8..10], &r.start.to_le_bytes());
                assert_eq!(&edge[10..12], &r.end.to_le_bytes());
            }
        }
    }
}
