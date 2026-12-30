//! The kinds of bus, London's double-deckers of every age and Karachi's painted minibuses, and of
//! New York's ambulances and other vehicles, and how big and how fast each is.
//!
//! Sizes: London Transport Museum's garden seat bus of 1881 and Routemaster RM1737, and
//! Wikipedia's pages on the AEC NS, AEC Regent III RT and MCW Metrobus. The sources leave out how
//! far apart the axles are, and the sizes of the knifeboard bus, the minibus and the ambulances:
//! those are close to photographs.

use super::cars::Car;
use super::carts::{Beast, Cart, Team};
use super::trikes::{Hue, Trike};

/// A make of bus, ambulance, cab, three-wheeler or cart.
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
    /// New York's Emergency Medical Service's ambulance: a pickup truck's cab and a box.
    NycEms,
    /// The same of the Fire Department, since 1996.
    Fdny,
    /// A cab of New York, or a car that drives itself.
    Car(Car),
    /// A three-wheeler for hire, and its paint.
    Trike(Trike, Hue),
    /// A cart or carriage of any town.
    Cart(Cart),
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
    /// The share of them that are on their way to a call, with lights and siren: they halt for
    /// nothing. The rest take their time.
    pub on_call: f64,
    /// Whether it halts at the bus stops.
    pub serves_stops: bool,
    /// Whether it is short and light: it turns a corner without swinging out for it, and takes
    /// bends and pulls away faster than a bus.
    pub nimble: bool,
}

/// The buses of a town in a year, each with its share of them.
pub type Mix = &'static [(Kind, f64)];

impl Kind {
    /// All but the cars ([`Car::ALL`]), the three-wheelers ([`Trike::ALL`]) and the carts
    /// ([`Cart::ALL`]).
    pub const ALL: [Kind; 10] = [
        Kind::Knifeboard,
        Kind::GardenSeat,
        Kind::Ns,
        Kind::Rt,
        Kind::Routemaster,
        Kind::Metrobus,
        Kind::LowFloor,
        Kind::Minibus,
        Kind::NycEms,
        Kind::Fdny,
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
            // As fast as they go on a call.
            Kind::NycEms | Kind::Fdny => (7.2, 1.0, 4.3, [12.0, 15.0]),
            Kind::Car(car) => return car.build(),
            Kind::Trike(trike, _) => return trike.build(),
            Kind::Cart(cart) => return cart.build(),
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
            on_call: if self.is_ambulance() { 0.5 } else { 0.0 },
            serves_stops: !self.is_ambulance(),
            nimble: false,
        }
    }

    pub const fn is_ambulance(self) -> bool {
        matches!(self, Kind::NycEms | Kind::Fdny)
    }

    /// Half its width (m), about.
    pub const fn half_width_m(self) -> f64 {
        match self {
            Kind::Car(_) | Kind::Cart(_) => 0.95,
            Kind::Trike(..) => 0.75,
            _ => 1.25,
        }
    }

    /// The animals that draw it, if any do.
    pub const fn team(self) -> Option<Team> {
        match self {
            Kind::Knifeboard | Kind::GardenSeat => Some(Team {
                beast: Beast::Horse,
                abreast: 2,
                rows: 1,
            }),
            Kind::Cart(cart) => Some(cart.team()),
            _ => None,
        }
    }

    /// Whether animals draw it.
    pub const fn is_drawn(self) -> bool {
        self.team().is_some()
    }

    /// Every kind, the cars and carts too, and each three-wheeler once.
    pub fn every() -> impl Iterator<Item = Kind> {
        let more = Car::ALL.map(Kind::Car).into_iter();
        let more = more.chain(Trike::ALL.map(|t| Kind::Trike(t, Hue::Any)));
        let more = more.chain(Cart::ALL.map(Kind::Cart));
        Kind::ALL.into_iter().chain(more)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axles_are_under_the_bus_and_horses_are_slow() {
        for kind in Kind::every() {
            let b = kind.build();
            assert!(b.front_m > 0.0 && b.wheelbase_m > 1.0, "{kind:?}");
            assert!(b.front_m + b.wheelbase_m < b.length_m, "{kind:?}");
            assert!(b.cruise[0] < b.cruise[1], "{kind:?}");
            assert_eq!(b.cruise[1] < 4.0, kind.is_drawn(), "{kind:?}");
        }
    }
}
