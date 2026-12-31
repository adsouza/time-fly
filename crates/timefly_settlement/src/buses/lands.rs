//! What drives a place's streets in a year where no table says ([`Town`] has the towns that have
//! one): the cars that drive themselves today ([`cars`]), or the three-wheelers ([`trikes`]) or
//! carts ([`carts`]) of the land that its nearest town lies in.
//!
//! [`Town`]: timefly_core::transport::buses::Town
use timefly_core::deep_time::CalendarYear;
use timefly_core::geo::{GeoDir, geo_to_latlon};
use timefly_core::settlement::city::sign_language::nearest_city;
use timefly_core::settlement::city::street_detail::country_style;
use timefly_core::transport::buses::cars::{self, MOST_ROBOTAXIS};
use timefly_core::transport::buses::carts::{self, Garb};
use timefly_core::transport::buses::kinds::Mix;
use timefly_core::transport::buses::trikes;

/// The cars, three-wheelers or carts of a place in a year.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Local {
    pub mix: Mix,
    /// The most of them about the eye at once.
    pub most: usize,
    pub keeps_left: bool,
}

/// How the drivers about `geo` dress in `year`.
pub fn garb_at(geo: GeoDir, year: CalendarYear) -> Garb {
    let near = nearest_city(geo, year.into());
    near.map_or(Garb::Cap, |(_, country)| carts::garb_in(country, year))
}

/// What drives the streets of the towns about `geo` in `year`, if anything does.
pub fn local_at(geo: GeoDir, year: CalendarYear) -> Option<Local> {
    let (lat, lon) = geo_to_latlon(geo);
    let mix = cars::robotaxis_at(lat, lon, year);
    if !mix.is_empty() {
        return Some(Local {
            mix,
            most: MOST_ROBOTAXIS,
            keeps_left: false,
        });
    }
    hired_or_drawn_at(geo, year)
}

/// The three-wheelers about `geo`, or else its carts.
fn hired_or_drawn_at(geo: GeoDir, year: CalendarYear) -> Option<Local> {
    // The search for the nearest town is long.
    if year < carts::FIRST {
        return None;
    }
    let (city, country) = nearest_city(geo, year.into())?;
    let (lat, lon) = geo_to_latlon(geo);
    let (near, at) = ((city, country), [lat, lon]);
    let (mix, most) = match trikes::trikes_near(near, at, year) {
        [] => (carts::carts_near(near, at, year), carts::most(year)),
        mix => (mix, trikes::most(year)),
    };
    (!mix.is_empty()).then(|| Local {
        mix,
        most,
        keeps_left: country_style(city, country, year.into()).left_hand(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::latlon_to_geo;
    use timefly_core::transport::buses::kinds::Kind;

    #[test]
    fn carts_keep_to_their_lands_side() {
        let about = |lat, lon, year| hired_or_drawn_at(latlon_to_geo(lat, lon), CalendarYear(year));
        let left = |lat, lon| about(lat, lon, 1900).unwrap().keeps_left;
        assert!(left(53.48, -2.24));
        assert!(!left(48.86, 2.35));
        assert!(left(28.65, 77.23));
        for year in [-5000, 500, 1991] {
            assert_eq!(about(48.86, 2.35, year), None, "{year}");
        }
    }

    #[test]
    fn cars_drive_themselves_in_phoenix_today() {
        let about = |year| local_at(latlon_to_geo(33.45, -112.07), CalendarYear(year));
        let robots = |l: Local| {
            let robot = |k: Kind| matches!(k, Kind::Car(c) if c.is_robotaxi());
            l.mix.iter().all(|m| robot(m.0))
        };
        let today = about(CalendarYear::PRESENT.0).unwrap();
        assert!(robots(today) && !today.keeps_left);
        assert_eq!(about(1991), None);
        assert!(!robots(about(1900).unwrap()));
    }

    #[test]
    fn the_drivers_of_london_wear_top_hats_and_then_caps() {
        let garb = |year| garb_at(latlon_to_geo(51.5, -0.12), CalendarYear(year));
        assert_eq!(garb(1857), Garb::Topper);
        assert_eq!(garb(1929), Garb::Cap);
    }
}
