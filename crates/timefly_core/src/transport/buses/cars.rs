//! Cars for hire: New York's yellow cabs of every age, and the cars that drive themselves about
//! the cities of the United States today, under their spinning lidars.
//!
//! Sources: Wikipedia's pages on the taxis of New York City (every medallion cab is yellow since
//! 1967; before then a cab was any colour its fleet liked) and on the Checker Marathon (its
//! wheelbase); the Taxi and Limousine Commission's report for 2025 (nearly half of today's cabs
//! take wheelchairs: most of those are minivans); myrobotaxi.org's list of the metros where cars
//! without drivers took passengers in December 2026, and which had the newer van. Other sizes
//! are the makers', from memory, or close to photographs.
use super::kinds::{Build, Kind, Mix};
use crate::deep_time::CalendarYear;

/// A make of car.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Car {
    /// The cab of the late 1920s: upright, with running boards and a spare wheel on its back.
    ModelK,
    /// The one of the years after the war, with rounded fenders.
    CheckerA4,
    /// The Checker Marathon, with a band of checks along its sides.
    Marathon,
    /// The big round sedan of the 1990s.
    Caprice,
    /// Today's hybrid SUV.
    Suv,
    /// Today's minivan, which takes wheelchairs.
    Minivan,
    /// A white electric car that drives itself.
    Robotaxi,
    /// The newer van that does.
    RobotaxiVan,
}

/// How cars of a make are measured, and how fast (m/s) they drive in town.
const fn sizes(car: Car) -> (f64, f64, f64, [f64; 2]) {
    match car {
        Car::ModelK => (4.7, 0.62, 3.23, [6.5, 9.0]),
        Car::CheckerA4 => (5.2, 0.86, 3.15, [8.0, 11.0]),
        Car::Marathon => (5.07, 0.86, 3.05, [9.0, 12.5]),
        Car::Caprice => (5.44, 1.07, 2.94, [9.0, 12.5]),
        // New York's limit has been 25 mph since 2014.
        Car::Suv => (4.6, 0.93, 2.69, [8.5, 11.2]),
        Car::Minivan => (5.17, 0.98, 3.06, [8.5, 11.2]),
        Car::Robotaxi => (4.68, 0.87, 2.99, [9.5, 13.4]),
        Car::RobotaxiVan => (4.69, 0.83, 3.01, [9.5, 13.4]),
    }
}

impl Car {
    pub const ALL: [Car; 8] = [
        Car::ModelK,
        Car::CheckerA4,
        Car::Marathon,
        Car::Caprice,
        Car::Suv,
        Car::Minivan,
        Car::Robotaxi,
        Car::RobotaxiVan,
    ];

    /// Whether it drives itself.
    pub const fn is_robotaxi(self) -> bool {
        matches!(self, Car::Robotaxi | Car::RobotaxiVan)
    }

    pub(super) const fn build(self) -> Build {
        let (length_m, front_m, wheelbase_m, cruise) = sizes(self);
        Build {
            length_m,
            front_m,
            wheelbase_m,
            cruise,
            // A cab stops wherever someone waves; the others where they are told to come.
            hailed_m: Some(if self.is_robotaxi() { 1_800.0 } else { 900.0 }),
            on_call: 0.0,
            serves_stops: false,
            nimble: true,
        }
    }
}

const fn k(car: Car, share: f64) -> (Kind, f64) {
    (Kind::Car(car), share)
}

const JAGUARS: Mix = &[k(Car::Robotaxi, 1.0)];
const SOME_VANS: Mix = &[k(Car::Robotaxi, 0.7), k(Car::RobotaxiVan, 0.3)];
const MOSTLY_VANS: Mix = &[k(Car::RobotaxiVan, 0.8), k(Car::Robotaxi, 0.2)];

/// Where the cars that drive themselves are: a middle (latitude and longitude), how far (km) from
/// it they go, and which they are. The circles come near the areas they serve.
const METROS: [([f64; 2], f64, Mix); 17] = [
    // Phoenix, with Scottsdale, Tempe and Chandler.
    ([33.44, -111.96], 30.0, SOME_VANS),
    // San Francisco, the Peninsula and Silicon Valley.
    ([37.71, -122.45], 13.0, SOME_VANS),
    ([37.53, -122.31], 13.0, SOME_VANS),
    ([37.38, -122.02], 17.0, SOME_VANS),
    // Los Angeles, from Santa Monica to downtown.
    ([34.02, -118.36], 18.0, SOME_VANS),
    // San Diego.
    ([32.77, -117.17], 13.0, MOSTLY_VANS),
    // Denver.
    ([39.74, -104.98], 13.0, MOSTLY_VANS),
    // Las Vegas.
    ([36.12, -115.17], 12.0, MOSTLY_VANS),
    // Dallas.
    ([32.80, -96.79], 13.0, JAGUARS),
    // Houston.
    ([29.76, -95.40], 14.0, JAGUARS),
    // San Antonio.
    ([29.43, -98.49], 11.0, JAGUARS),
    // Austin.
    ([30.28, -97.74], 12.0, JAGUARS),
    // Atlanta.
    ([33.77, -84.38], 11.0, JAGUARS),
    // Nashville.
    ([36.16, -86.78], 11.0, JAGUARS),
    // Orlando.
    ([28.49, -81.42], 16.0, JAGUARS),
    // Tampa.
    ([27.96, -82.47], 11.0, JAGUARS),
    // Miami.
    ([25.79, -80.21], 13.0, JAGUARS),
];

/// The most of them on the streets about the eye at once.
pub const MOST_ROBOTAXIS: usize = 14;

/// The cars that drive themselves about a place in `year`. None where there are none.
pub fn robotaxis_at(lat: f64, lon: f64, year: CalendarYear) -> Mix {
    const DEGREE_KM: f64 = super::DEGREE_M / 1_000.0;
    if year != CalendarYear::PRESENT {
        return &[];
    }
    let served = |&&([y, x], reach_km, _): &&([f64; 2], f64, Mix)| {
        let across = (lon - x) * lat.to_radians().cos();
        (lat - y).hypot(across) * DEGREE_KM < reach_km
    };
    METROS.iter().find(served).map_or(&[], |(_, _, mix)| mix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cars_drive_themselves_today_in_the_metros_that_have_them() {
        let top = |lat, lon| robotaxis_at(lat, lon, CalendarYear::PRESENT).first();
        for (lat, lon, car) in [
            (33.448, -112.074, Car::Robotaxi),    // Phoenix
            (33.306, -111.841, Car::Robotaxi),    // Chandler
            (34.050, -118.250, Car::Robotaxi),    // downtown Los Angeles
            (34.015, -118.491, Car::Robotaxi),    // Santa Monica
            (37.790, -122.400, Car::Robotaxi),    // San Francisco
            (37.387, -122.083, Car::Robotaxi),    // Mountain View
            (32.716, -117.161, Car::RobotaxiVan), // San Diego
            (30.267, -97.743, Car::Robotaxi),     // Austin
        ] {
            assert_eq!(top(lat, lon), Some(&k(car, top(lat, lon).unwrap().1)));
        }
        for (lat, lon) in [
            (40.757, -73.985),  // New York
            (41.879, -87.636),  // Chicago
            (37.804, -122.271), // Oakland
            (51.507, -0.128),
        ] {
            assert_eq!(top(lat, lon), None, "{lat}, {lon}");
        }
        assert!(robotaxis_at(33.448, -112.074, CalendarYear(1991)).is_empty());
    }

    #[test]
    fn every_metros_mix_is_whole() {
        for (_, _, mix) in METROS {
            let whole: f64 = mix.iter().map(|m| m.1).sum();
            assert!((whole - 1.0).abs() < 1e-9, "{mix:?}");
            let robots = |(kind, _): &(Kind, f64)| matches!(kind, Kind::Car(c) if c.is_robotaxi());
            assert!(mix.iter().all(robots));
        }
    }
}
