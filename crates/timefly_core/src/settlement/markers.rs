//! Historical settlement markers combining documented evidence with city fidelity checks.

use crate::deep_time::YearsBp;

use super::city;
use super::documented::{
    Evidence, HistoricalMarker, evidence, mark_nearest_canals, mark_nearest_landmarks,
};

/// Historical settlement markers with cartographic priority and high-fidelity status at `age`.
pub fn historical_markers(age: YearsBp) -> Vec<HistoricalMarker> {
    let year = age.date();
    let found: Vec<Evidence> = evidence(age).collect();
    let active: Vec<_> = found
        .iter()
        .filter_map(|e| match e {
            Evidence::City(city, people) => Some((*city, *people)),
            _ => None,
        })
        .collect();
    let mut detailed_city: Vec<bool> = active
        .iter()
        .map(|&(city, _)| {
            city::has_traced_wall_at(city, year)
                || city::has_historic_quarter_at(year, city.lat_deg, city.lon_deg)
                || city::badgir_chance(city.lat_deg, city.lon_deg, year) > 0.0
        })
        .collect();
    mark_nearest_landmarks(&active, age, &mut detailed_city);
    mark_nearest_canals(&active, age.year(), &mut detailed_city);
    let mut detailed_city = detailed_city.into_iter();

    found
        .iter()
        .map(|e| {
            let walled = |lat, lon| city::standalone_traced_wall_holds(lat, lon, year);
            HistoricalMarker {
                centre: e.centre(),
                priority: e.priority(),
                detailed: match e {
                    Evidence::Site(site) => {
                        let (lat, lon) = crate::geo::geo_to_latlon(site.centre);
                        site.city() || walled(lat, lon)
                    }
                    Evidence::Mapped(fp) => walled(fp.at[0], fp.at[1]),
                    Evidence::CliffVillage(_) => true,
                    Evidence::City(..) => detailed_city.next().unwrap_or(false),
                },
            }
        })
        .collect()
}
