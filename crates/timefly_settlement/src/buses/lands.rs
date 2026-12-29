//! The carts about a place in a year: what [`timefly_core::transport::buses::carts`] says of the
//! land that its nearest town lies in.
use timefly_core::deep_time::CalendarYear;
use timefly_core::geo::{GeoDir, geo_to_latlon};
use timefly_core::settlement::city::shopfronts::nearest_city;
use timefly_core::settlement::city::street_detail::country_style;
use timefly_core::transport::buses::carts::{self, Garb};
use timefly_core::transport::buses::kinds::Mix;

/// The carts of a place in a year.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Carts {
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

/// The carts on the streets of the towns about `geo` in `year`, if there were any.
pub fn carts_at(geo: GeoDir, year: CalendarYear) -> Option<Carts> {
    // The search for the nearest town is long.
    if year < carts::FIRST {
        return None;
    }
    let (city, country) = nearest_city(geo, year.into())?;
    let (lat, lon) = geo_to_latlon(geo);
    let mix = carts::carts_near((city, country), [lat, lon], year);
    (!mix.is_empty()).then(|| Carts {
        mix,
        most: carts::most(year),
        keeps_left: country_style(city, country, year.into()).left_hand(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::latlon_to_geo;

    #[test]
    fn carts_keep_to_their_lands_side() {
        let about = |lat, lon, year| carts_at(latlon_to_geo(lat, lon), CalendarYear(year));
        let left = |lat, lon| about(lat, lon, 1900).unwrap().keeps_left;
        assert!(left(53.48, -2.24));
        assert!(!left(48.86, 2.35));
        assert!(left(28.65, 77.23));
        for year in [-5000, 500, 1991] {
            assert_eq!(about(48.86, 2.35, year), None, "{year}");
        }
    }

    #[test]
    fn the_drivers_of_london_wear_top_hats_and_then_caps() {
        let garb = |year| garb_at(latlon_to_geo(51.5, -0.12), CalendarYear(year));
        assert_eq!(garb(1857), Garb::Topper);
        assert_eq!(garb(1929), Garb::Cap);
    }
}
