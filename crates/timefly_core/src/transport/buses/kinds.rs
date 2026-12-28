//! The kinds of bus: London's double-deckers of every age and Karachi's painted minibuses, and
//! how big and how fast each is.
//!
//! Sizes: London Transport Museum's garden seat bus of 1881 and Routemaster RM1737, and
//! Wikipedia's pages on the AEC NS, AEC Regent III RT and MCW Metrobus. The sources leave out how
//! far apart the axles are, and the sizes of the knifeboard bus and the minibus: those are close
//! to photographs.

/// A make of bus.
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
    /// Karachi's W-11 minibus: a small truck under a body of painted steel.
    Minibus,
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
    /// How far (m) it drives, more or less, from one passenger who waves it down along the road
    /// to the next. `None` if it only halts at its stops.
    pub hailed_m: Option<f64>,
}

/// The buses of a town in a year, each with its share of them.
pub type Mix = &'static [(Kind, f64)];

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::Knifeboard,
        Kind::GardenSeat,
        Kind::Ns,
        Kind::Rt,
        Kind::Routemaster,
        Kind::Metrobus,
        Kind::LowFloor,
        Kind::Minibus,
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
            // They race each other for passengers.
            Kind::Minibus => (7.3, 1.25, 3.85, [10.0, 13.5]),
        };
        Build {
            length_m,
            front_m,
            wheelbase_m,
            cruise,
            hailed_m: match self {
                Kind::Minibus => Some(450.0),
                _ => None,
            },
        }
    }

    /// Whether horses draw it.
    pub const fn has_horses(self) -> bool {
        matches!(self, Kind::Knifeboard | Kind::GardenSeat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
