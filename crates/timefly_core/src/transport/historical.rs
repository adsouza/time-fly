//! Dated crossing alignments missing from the regional rail and streetcar exports: the track
//! a bridge carried in years the exports don't cover. The source ledger is in
//! `data/landmarks/sites/bridge_routes/README.md`.
use crate::deep_time::CalendarYear;
use std::sync::LazyLock;

/// One dated alignment over a landmark bridge, in one rail cell.
#[derive(serde::Deserialize)]
pub struct Route {
    /// The landmark id of the bridge it crosses.
    pub bridge: String,
    /// The rail cell it lies in (tile × 2500 + slot).
    pub cell: usize,
    pub start: u16,
    pub end: u16,
    /// A streetcar line, else a railway.
    pub tram: bool,
    /// Edges as a rail tile stores them: two points in the cell's frame.
    pub edges: Vec<[i16; 4]>,
}

static ROUTES: LazyLock<Vec<Route>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/bridge_routes/rail.json"
    ))
    .expect("dated bridge tracks")
});

/// Every dated alignment. The table is compiled in and checked by its tests.
pub fn routes() -> &'static [Route] {
    &ROUTES
}

impl Route {
    /// Whether the alignment runs in rail cell `cell` in `year` ([`super::runs`]).
    pub fn runs(&self, cell: usize, year: CalendarYear) -> bool {
        self.cell == cell && super::runs(self.start, self.end, year)
    }

    /// The alignment as a rail tile's edge records (four `i16` words, then the start and end
    /// years), so the shell's tile decoder, clipping and track fitting take it unchanged. The
    /// records carry no rolling stock classification.
    pub fn records(&self) -> Vec<u8> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keep_the_porto_trolleybus_years_free_of_deck_rails() {
        let modes = |year| {
            routes()
                .iter()
                .filter(|r| r.runs(4765563, year))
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
    fn routes_are_dated_and_their_records_carry_the_dates() {
        for r in routes() {
            assert!(
                r.start > 0
                    && r.start < r.end
                    && CalendarYear(i32::from(r.end)) <= CalendarYear::PRESENT
            );
            assert!(!r.runs(r.cell + 1, CalendarYear(i32::from(r.start))));
            assert!(!r.runs(r.cell, CalendarYear(i32::from(r.start) - 1)));
            assert!(r.runs(r.cell, CalendarYear(i32::from(r.start))));
            assert!(!r.runs(r.cell, CalendarYear(i32::from(r.end))));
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
