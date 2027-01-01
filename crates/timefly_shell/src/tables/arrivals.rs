//! How much of the world's data has reached the page, for its loading screen. A first visit
//! downloads all of it, which can take minutes, so the screen says how far it is, moves its bar,
//! and names a part of the world that is arriving.

use std::cell::{Cell, RefCell};
use timefly_core::packed::Table;

/// How long a part's name stays, so that it can be read. The tables arrive together, a piece of
/// one and then of another.
const NAMED_FOR_MS: f64 = 1_500.;

/// What the loading screen shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub message: String,
    pub done: u64,
    pub total: u64,
}

/// The bytes of each of some tables that are here.
pub struct Arrivals {
    tables: Vec<&'static Table>,
    bytes: RefCell<Vec<u64>>,
    /// The part named, and since when.
    part: Cell<(&'static str, f64)>,
    /// The message on the screen, once the screen is on this step.
    said: RefCell<Option<String>>,
}

impl Arrivals {
    pub fn of(tables: Vec<&'static Table>) -> Self {
        Self {
            bytes: RefCell::new(vec![0; tables.len()]),
            part: Cell::new((tables.first().map_or("", |t| part_of(t.path)), 0.)),
            said: RefCell::new(None),
            tables,
        }
    }

    /// The present try at `table` has `bytes` of it so far. Gives what to show if that changes
    /// the message: a page needn't be told of every piece.
    pub fn arrived(&self, table: &Table, bytes: u64, now_ms: f64) -> Option<Shown> {
        let at = self.tables.iter().position(|t| t.path == table.path)?;
        // Another deploy's table can be longer than this build's.
        self.bytes.borrow_mut()[at] = bytes.min(table.bytes);
        if bytes > 0 && now_ms - self.part.get().1 >= NAMED_FOR_MS {
            self.part.set((part_of(table.path), now_ms));
        }
        let shown = self.shown();
        let mut said = self.said.borrow_mut();
        let changed = said.as_ref().is_some_and(|said| *said != shown.message);
        changed.then(|| {
            *said = Some(shown.message.clone());
            shown
        })
    }

    /// The loading screen has come to this step. What to show at once: the downloads began
    /// before.
    pub fn begin_showing(&self) -> Shown {
        let shown = self.shown();
        *self.said.borrow_mut() = Some(shown.message.clone());
        shown
    }

    /// The bytes that are here, of all the tables.
    pub fn done(&self) -> u64 {
        self.bytes.borrow().iter().sum()
    }

    fn shown(&self) -> Shown {
        let done = self.done();
        let total = self.tables.iter().map(|t| t.bytes).sum();
        let mb = |bytes: u64| bytes as f64 / 1e6;
        let part = if done == total {
            "Checking it"
        } else {
            self.part.get().0
        };
        Shown {
            message: format!(
                "Loading the world’s data: {:.0} of {:.0} MB\n{part}…",
                mb(done),
                mb(total)
            ),
            done,
            total,
        }
    }
}

/// Folders under `data/` and what the tables in them hold, the first that fits.
const PARTS: [(&str, &str); 18] = [
    ("hydrology/ohm/", "Old canals and rivers"),
    ("hydrology/", "Rivers, lakes and shores"),
    ("terrain/", "Hills and valleys"),
    ("vegetation/", "Forests"),
    ("aviation/", "Airports"),
    ("culture/", "Cities and cultures"),
    ("landmarks/", "Landmarks"),
    ("buildings/", "Buildings"),
    ("streetcars/", "Streetcars"),
    ("aerialways/", "Cable cars"),
    ("roads/", "Roads"),
    ("railways/", "Railways"),
    ("osm/history/", "Old streets"),
    ("industry/wind", "Windmills and wind farms"),
    ("industry/", "Industry"),
    ("golf/", "Golf courses"),
    ("power/", "Power lines"),
    ("landuse/", "Farmland and parks"),
];

fn part_of(path: &str) -> &'static str {
    PARTS
        .iter()
        .find(|(folder, _)| path.starts_with(folder))
        .map_or("More of the world", |(_, part)| part)
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::packed::fetched_tables;

    fn all() -> Arrivals {
        Arrivals::of(fetched_tables().iter().collect())
    }

    fn table(path: &str) -> &'static Table {
        fetched_tables().iter().find(|t| t.path == path).unwrap()
    }

    fn lines(shown: &Shown) -> (&str, &str) {
        shown.message.split_once('\n').unwrap()
    }

    #[test]
    fn every_table_belongs_to_a_named_part() {
        for t in fetched_tables() {
            assert!(
                PARTS.iter().any(|(folder, _)| t.path.starts_with(folder)),
                "{} has no name for the loading screen",
                t.path
            );
        }
    }

    #[test]
    fn the_screen_hears_nothing_before_its_step_then_each_new_message_once() {
        let arrivals = all();
        let forests = table("vegetation/forests.bin");
        assert_eq!(arrivals.arrived(forests, 3_000_000, 0.), None);
        let first = arrivals.begin_showing();
        assert_eq!(first.done, 3_000_000);
        assert!(
            lines(&first)
                .0
                .starts_with("Loading the world’s data: 3 of ")
        );
        assert_eq!(arrivals.arrived(forests, 3_000_100, 1.), None);
        let next = arrivals.arrived(forests, 4_000_000, 2.).unwrap();
        assert!(lines(&next).0.contains(": 4 of "));
    }

    #[test]
    fn a_part_is_named_long_enough_to_read() {
        let arrivals = all();
        arrivals.begin_showing();
        let forests = table("vegetation/forests.bin");
        let grounds = table("buildings/modern/grounds.bin");
        let at = |table, bytes, now| arrivals.arrived(table, bytes, now).unwrap();
        assert_eq!(lines(&at(forests, 1_000_000, 2_000.)).1, "Forests…");
        assert_eq!(lines(&at(grounds, 1_000_000, 2_100.)).1, "Forests…");
        assert_eq!(lines(&at(grounds, 2_000_000, 3_600.)).1, "Buildings…");
    }

    #[test]
    fn a_new_try_counts_from_nothing_and_a_longer_table_as_whole() {
        let arrivals = all();
        arrivals.begin_showing();
        let forests = table("vegetation/forests.bin");
        let done = |bytes| arrivals.arrived(forests, bytes, 0.).unwrap().done;
        assert_eq!(done(9_000_000), 9_000_000);
        assert_eq!(done(0), 0);
        assert_eq!(done(u64::MAX), forests.bytes);
    }

    #[test]
    fn all_of_it_is_the_total() {
        let arrivals = all();
        for t in fetched_tables() {
            arrivals.arrived(t, t.bytes, 0.);
        }
        let shown = arrivals.begin_showing();
        assert_eq!(shown.done, shown.total);
        assert_eq!(lines(&shown).1, "Checking it…");
    }
}
