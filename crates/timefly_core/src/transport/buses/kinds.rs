//! The double-deckers of each age of London: which drive in a year, and how big and how fast
//! each is.
//!
//! Sizes: London Transport Museum's garden seat bus of 1881 and Routemaster RM1737, and
//! Wikipedia's pages on the AEC NS, AEC Regent III RT and MCW Metrobus. The sources leave out how
//! far apart the axles are, and the knifeboard bus's size: those are close to photographs.
use crate::deep_time::CalendarYear;

/// A make of double-decker.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// Two horses, and one long bench along the roof: from the Great Exhibition's year.
    Knifeboard,
    /// Two horses, and rows of seats on the roof up a curved stair.
    GardenSeat,
    /// The General's NS, with a roof over the upper deck and its stair in the open.
    Ns,
    Rt,
    Routemaster,
    Metrobus,
    /// Today's low-floor bus.
    LowFloor,
}

/// How big a bus is and how it drives.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Build {
    /// From end to end (m), with its horses.
    pub length_m: f64,
    /// From that front to the front axle (m), and from there to the back one.
    pub front_m: f64,
    pub wheelbase_m: f64,
    /// The speeds (m/s) it drives at on a clear road, from the slowest driver to the fastest.
    pub cruise: [f64; 2],
}

/// The buses of a year, each with its share of them.
pub type Mix = &'static [(Kind, f64)];

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::Knifeboard,
        Kind::GardenSeat,
        Kind::Ns,
        Kind::Rt,
        Kind::Routemaster,
        Kind::Metrobus,
        Kind::LowFloor,
    ];

    pub const fn build(self) -> Build {
        let (length_m, front_m, wheelbase_m, cruise) = match self {
            Kind::Knifeboard => (6.7, 3.5, 1.9, [2.2, 3.0]),
            // At nearly 8 mph (3.6 m/s) at best.
            Kind::GardenSeat => (7.5, 3.6, 2.2, [2.6, 3.5]),
            Kind::Ns => (7.7, 0.6, 4.7, [5.2, 7.0]),
            Kind::Rt => (7.92, 0.75, 4.98, [7.0, 8.9]),
            Kind::Routemaster => (8.4, 0.8, 5.13, [7.2, 9.1]),
            Kind::Metrobus => (9.7, 2.5, 5.0, [7.2, 9.1]),
            // Up to 20 mph, most of London's limit now.
            Kind::LowFloor => (10.9, 2.75, 5.4, [7.4, 8.9]),
        };
        Build {
            length_m,
            front_m,
            wheelbase_m,
            cruise,
        }
    }

    /// Whether horses draw it.
    pub const fn has_horses(self) -> bool {
        matches!(self, Kind::Knifeboard | Kind::GardenSeat)
    }

    /// The double-deckers on London's streets in `year`: none before 1851, when seats along the
    /// roof became general.
    pub fn in_year(year: CalendarYear) -> Mix {
        const LAST: [(i32, Mix); 7] = [
            (1850, &[]),
            (1880, &[(Kind::Knifeboard, 1.0)]),
            (1910, &[(Kind::GardenSeat, 1.0)]),
            (1938, &[(Kind::Ns, 1.0)]),
            (1958, &[(Kind::Rt, 1.0)]),
            // The last RTs ran until 1979.
            (1979, &[(Kind::Routemaster, 0.85), (Kind::Rt, 0.15)]),
            (2005, &[(Kind::Routemaster, 0.6), (Kind::Metrobus, 0.4)]),
        ];
        LAST.iter()
            .find(|(last, _)| year <= *last)
            .map_or(&[(Kind::LowFloor, 1.0)], |(_, mix)| mix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stop_from_1857_has_its_own_buses() {
        let most = |year| {
            let mix = Kind::in_year(CalendarYear(year));
            let top = mix.iter().max_by(|a, b| a.1.total_cmp(&b.1));
            top.map(|(kind, _)| *kind)
        };
        assert_eq!(most(1820), None);
        assert_eq!(most(1857), Some(Kind::Knifeboard));
        assert_eq!(most(1900), Some(Kind::GardenSeat));
        assert_eq!(most(1929), Some(Kind::Ns));
        assert_eq!(most(1950), Some(Kind::Rt));
        assert_eq!(most(1974), Some(Kind::Routemaster));
        assert_eq!(most(1991), Some(Kind::Routemaster));
        let now = Kind::in_year(CalendarYear::PRESENT);
        assert_eq!(now, [(Kind::LowFloor, 1.0)]);
    }

    #[test]
    fn axles_are_under_the_bus_and_horses_are_slow() {
        for kind in Kind::ALL {
            let b = kind.build();
            assert!(b.front_m > 0.0 && b.wheelbase_m > 1.0, "{kind:?}");
            assert!(b.front_m + b.wheelbase_m < b.length_m, "{kind:?}");
            assert!(b.cruise[0] < b.cruise[1], "{kind:?}");
            assert_eq!(b.cruise[1] < 4.0, kind.has_horses(), "{kind:?}");
        }
    }
}
