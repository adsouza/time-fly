//! The doors along a platform's edge, which open and close with those of the train.
//!
//! Which stations have them, and how high they are, is from what is written of each line: the
//! sources are in `data/README.md`. New York has none.

use super::{City, Station};
use crate::deep_time::CalendarYear;

/// How high they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Gates {
    /// A wall of glass over the heads of those who wait.
    Tall,
    /// A fence up to their chests, on the platforms that bear no more.
    Low,
}

/// The first of them stood in Paris in 1998, and the older lines had theirs by 2018: none did at
/// the game's stops before the present.
const SINCE: CalendarYear = CalendarYear(2018);

/// Where Shanghai's second line began, whose platforms were built without them, and the last of
/// its stations then.
const EARLY: [&str; 2] = ["Songhong Road", "Longyang Road"];

/// The stations of Paris's line 13 that have them: the crowded ones.
const CROWDED: [&str; 12] = [
    "Basilique de Saint-Denis",
    "Champs-Élysées - Clemenceau",
    "Duroc",
    "Invalides",
    "Liège",
    "Miromesnil",
    "Montparnasse - Bienvenüe",
    "Place de Clichy",
    "Saint-Denis - Porte de Paris",
    "Saint-François-Xavier",
    "Saint-Lazare",
    "Varenne",
];

impl Station {
    /// The doors along its platforms in `year`, if it has any.
    pub fn gates(&self, year: CalendarYear) -> Option<Gates> {
        if year < SINCE {
            return None;
        }
        let route = self.routes.first()?.as_str();
        match (self.division.city(), route) {
            (City::NewYork, _) => None,
            (City::Beijing, "BJ1" | "BJ2" | "BJ13") => Some(Gates::Low),
            (City::Shanghai, "SH2") if self.is_between(EARLY) => Some(Gates::Low),
            (City::Beijing | City::Shanghai | City::Seoul, _) | (_, "PA14") => Some(Gates::Tall),
            (City::Paris, "PA1" | "PA4") => Some(Gates::Low),
            (City::Paris, "PA13" | "PA13C") => {
                CROWDED.contains(&self.name.as_str()).then_some(Gates::Low)
            }
            (City::Paris, _) => None,
        }
    }

    /// Whether it is one of the stations of its line from the one of these names to the other.
    fn is_between(&self, names: [&str; 2]) -> bool {
        let Some(line) = self.routes.first().and_then(|r| super::cities::line(r)) else {
            return false;
        };
        let place = |of: &dyn Fn(&Station) -> bool| {
            let mut stops = line.stops.iter();
            stops.position(|stop| super::stations().iter().any(|s| s.stop == *stop && of(s)))
        };
        let [first, last] = names.map(|name| place(&|s| s.name == name));
        let own = place(&|s| s.stop == self.stop);
        first <= own && own <= last
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::subway::stations;

    fn gates(route: &str, name: &str) -> Option<Gates> {
        let own = |s: &&Station| s.name == name && s.routes.iter().any(|r| r == route);
        let station = stations().iter().find(own);
        let station = station.unwrap_or_else(|| panic!("{route} {name}"));
        station.gates(CalendarYear::PRESENT)
    }

    #[test]
    fn a_platform_has_the_doors_its_line_has() {
        assert_eq!(gates("SH2", "People's Square"), Some(Gates::Low));
        assert_eq!(gates("SH2", "Lingkong Road"), Some(Gates::Tall));
        assert_eq!(gates("SH2", "Panxiang Road"), Some(Gates::Tall));
        assert_eq!(gates("SL2", "Gangnam"), Some(Gates::Tall));
        assert_eq!(gates("PA13", "Miromesnil"), Some(Gates::Low));
        assert_eq!(gates("PA13", "Pernety"), None);
        assert_eq!(gates("PA1", "Bastille"), Some(Gates::Low));
        assert_eq!(gates("PA5", "Bastille"), None);
        // Every name of the lists is a station's.
        for name in CROWDED {
            assert_eq!(gates("PA13", name), Some(Gates::Low));
        }
        for name in EARLY {
            assert_eq!(gates("SH2", name), Some(Gates::Low));
        }
    }

    #[test]
    fn there_were_none_before_this_century() {
        for station in stations() {
            assert_eq!(station.gates(CalendarYear(1991)), None);
            if station.division.city() == City::NewYork {
                assert_eq!(station.gates(CalendarYear::PRESENT), None);
            }
        }
    }
}
