//! The towns whose buses or ambulances drive: where their streets lie, and which each year had.
use std::sync::LazyLock;

use super::Network;
use super::carts::Cart;
use super::kinds::{Kind, Mix};
use crate::deep_time::CalendarYear;

/// A town with buses or ambulances on its streets.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Town {
    London,
    Karachi,
    /// Manhattan, and Brooklyn and Queens across the river. They keep right.
    NewYork,
}

impl Town {
    pub const ALL: [Town; 3] = [Town::London, Town::Karachi, Town::NewYork];

    /// The ground its table covers: the west, south, east and north edges (degrees).
    pub(super) const fn bounds(self) -> [f64; 4] {
        match self {
            Town::London => [-0.27, 51.43, 0.04, 51.59],
            Town::Karachi => [66.92, 24.77, 67.17, 25.03],
            Town::NewYork => [-74.04, 40.68, -73.89, 40.85],
        }
    }

    /// The town whose streets lie about a place.
    pub fn at(lat: f64, lon: f64) -> Option<Town> {
        Self::ALL.into_iter().find(|town| {
            let [west, south, east, north] = town.bounds();
            (west..east).contains(&lon) && (south..north).contains(&lat)
        })
    }

    /// Its streets, unpacked the first time they are asked for.
    pub fn streets(self) -> &'static Network {
        static LONDON: LazyLock<Network> = LazyLock::new(|| {
            Network::unpack(include_bytes!("../../../../../data/buses/london.bin"))
        });
        static KARACHI: LazyLock<Network> = LazyLock::new(|| {
            Network::unpack(include_bytes!("../../../../../data/buses/karachi.bin"))
        });
        static NEW_YORK: LazyLock<Network> = LazyLock::new(|| {
            Network::unpack(include_bytes!("../../../../../data/buses/new_york.bin")).on_the_right()
        });
        match self {
            Town::London => &LONDON,
            Town::Karachi => &KARACHI,
            Town::NewYork => &NEW_YORK,
        }
    }

    /// The most of them about the eye at once.
    pub fn most(self) -> usize {
        match self {
            Town::London | Town::Karachi => 26,
            Town::NewYork => 2,
        }
    }

    /// The buses on its streets in `year`, and London's cabs, drays and vans among them.
    pub fn buses(self, year: CalendarYear) -> Mix {
        let (last, now): (&[(i32, Mix)], Mix) = match self {
            // Double-deckers, from 1851 on: when seats along the roof became general. The cabs,
            // drays and vans about them went behind horses for as long as the buses did, and the
            // brewers' and bakers' for longer. Before 1851 the carts of all Britain drive.
            Town::London => (
                &[
                    (1850, &[]),
                    (
                        1880,
                        &[
                            (Kind::Knifeboard, 0.4),
                            (Kind::Cart(Cart::Hansom), 0.2),
                            (Kind::Cart(Cart::Cab), 0.15),
                            (Kind::Cart(Cart::Dray), 0.15),
                            (Kind::Cart(Cart::DeliveryVan), 0.1),
                        ],
                    ),
                    (
                        1910,
                        &[
                            (Kind::GardenSeat, 0.4),
                            (Kind::Cart(Cart::Hansom), 0.25),
                            (Kind::Cart(Cart::Cab), 0.1),
                            (Kind::Cart(Cart::Dray), 0.12),
                            (Kind::Cart(Cart::DeliveryVan), 0.13),
                        ],
                    ),
                    (
                        1938,
                        &[
                            (Kind::Ns, 0.85),
                            (Kind::Cart(Cart::DeliveryVan), 0.1),
                            (Kind::Cart(Cart::Dray), 0.05),
                        ],
                    ),
                    (1958, &[(Kind::Rt, 1.0)]),
                    // The last RTs ran until 1979.
                    (1979, &[(Kind::Routemaster, 0.85), (Kind::Rt, 0.15)]),
                    (2005, &[(Kind::Routemaster, 0.6), (Kind::Metrobus, 0.4)]),
                ],
                &[(Kind::LowFloor, 1.0)],
            ),
            // The W-11 has run since 1979. The minibuses before it were plain vans.
            Town::Karachi => (&[(1978, &[])], &[(Kind::Minibus, 1.0)]),
            // The city's own ambulances went to the Fire Department in March 1996. The truck
            // with a box on its back came in during the 1970s.
            Town::NewYork => (
                &[(1977, &[]), (1995, &[(Kind::NycEms, 1.0)])],
                &[(Kind::Fdny, 1.0)],
            ),
        };
        let then = last.iter().find(|(last, _)| year <= *last);
        then.map_or(now, |(_, mix)| mix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn most(town: Town, year: i32) -> Option<Kind> {
        let mix = town.buses(CalendarYear(year));
        let top = mix.iter().max_by(|a, b| a.1.total_cmp(&b.1));
        top.map(|(kind, _)| *kind)
    }

    #[test]
    fn every_stop_in_london_from_1857_has_its_own_buses() {
        let most = |year| most(Town::London, year);
        assert_eq!(most(1820), None);
        assert_eq!(most(1857), Some(Kind::Knifeboard));
        assert_eq!(most(1900), Some(Kind::GardenSeat));
        assert_eq!(most(1929), Some(Kind::Ns));
        assert_eq!(most(1950), Some(Kind::Rt));
        assert_eq!(most(1974), Some(Kind::Routemaster));
        assert_eq!(most(1991), Some(Kind::Routemaster));
        let now = Town::London.buses(CalendarYear::PRESENT);
        assert_eq!(now, [(Kind::LowFloor, 1.0)]);
    }

    #[test]
    fn karachi_has_its_painted_minibuses_from_1979() {
        let most = |year| most(Town::Karachi, year);
        assert_eq!(most(1974), None);
        assert_eq!(most(1991), Some(Kind::Minibus));
        assert_eq!(most(CalendarYear::PRESENT.0), Some(Kind::Minibus));
    }

    #[test]
    fn new_yorks_ambulances_change_hands_in_1996() {
        let most = |year| most(Town::NewYork, year);
        assert_eq!(most(1974), None);
        assert_eq!(most(1991), Some(Kind::NycEms));
        assert_eq!(most(CalendarYear::PRESENT.0), Some(Kind::Fdny));
    }

    #[test]
    fn a_town_is_found_where_it_lies() {
        assert_eq!(Town::at(51.51, -0.13), Some(Town::London));
        assert_eq!(Town::at(24.87, 67.03), Some(Town::Karachi));
        assert_eq!(Town::at(40.75, -73.98), Some(Town::NewYork));
        assert_eq!(Town::at(48.86, 2.35), None);
    }
}
