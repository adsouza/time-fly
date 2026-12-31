//! Which part of the world a place belongs to, and in which age of people, for the music the game
//! plays in the clouds (`timefly::audio::cloud_music`; owner, 2026-12-22):
//!
//! - back to 3000 BCE each part of the world has a piece of its own, and the Americas others while
//!   their own peoples hold the land;
//! - from there back to 315,000 years ago the first people have one piece, the same everywhere;
//! - before that there is only what the animals would play.
//!
//! A part is told by the country of the nearest recorded city of today ([`super::recorded`]),
//! which reaches over empty land and sea, except where the nearest city is of another world: the
//! polar ice, the Inuit's north, the Pacific's islands, New Zealand, Hawaii and Australia are told by
//! their bounds. So are the parts of a country, or of South Asia, whose music differs.

use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{GeoDir, geo_to_latlon};

use super::languages::indigenous_americas;
use super::recorded::shipped_cities;

/// The first year in which each part of the world has its own music.
const OWN_MUSIC_FROM: YearCe = YearCe(-3000.0);
/// How long ago the first people's music begins (years): the first *Homo sapiens*, at Jebel
/// Irhoud, as `human_arrival.json` has Africa peopled.
pub const FIRST_PEOPLE_YEARS: YearsBp = YearsBp(315_000.0);

/// A part of the world with a music of its own, or an age that has one everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WorldPart {
    WestAfrica,
    /// Africa's east, middle and south, and Madagascar.
    SouthernAfrica,
    /// North Africa, the Middle East, the Caucasus and Iran.
    MiddleEast,
    /// Central Asia, Mongolia and Siberia.
    Steppe,
    /// The Indus and the Ganges, and the hills south of them as far as Maharashtra.
    NorthIndia,
    /// Bengal, Assam and Odisha.
    Bengal,
    /// India's south, Sri Lanka and the Maldives.
    SouthIndia,
    /// Kashmir, Nepal, Bhutan and Tibet.
    Himalaya,
    China,
    JapanKorea,
    /// Myanmar to Vietnam.
    SoutheastAsia,
    /// The Malay world and the Philippines.
    IslandSoutheastAsia,
    /// Europe's north and west, France with them.
    NorthernEurope,
    Mediterranean,
    EasternEurope,
    /// Greenland, Canada's north and Alaska's north and west, in every age.
    Inuit,
    /// North America while its own peoples hold it, and after.
    NorthAmericaFirst,
    NorthAmerica,
    /// Mexico to Panama, likewise.
    MesoamericaFirst,
    CentralAmerica,
    /// The Andes' own peoples, and then the countries along them.
    AndesFirst,
    Andes,
    /// The peoples of the Amazon, the Caribbean and the southern plains.
    LowlandsFirst,
    /// With the Guianas.
    Caribbean,
    Brazil,
    /// The cattle plains of Venezuela, Colombia and Argentina, with Paraguay, Uruguay and Chile.
    Plains,
    Australia,
    Pacific,
    /// Antarctica, and the Arctic's islands off Europe and Siberia.
    Ice,
    /// Anywhere before 3000 BCE, back to 315,000 years ago.
    FirstPeople,
    /// Anywhere before that.
    Beasts,
}

/// The part of the world most of a country, as the recorded cities name it, belongs to ([`within`]
/// has the rest): the Americas' as they are today. `None` for a country this table doesn't know.
pub fn of_country(country: &str) -> Option<WorldPart> {
    use WorldPart::*;
    Some(match country {
        "Benin" | "Burkina Faso" | "Chad" | "Cote D'Ivoire" | "Ghana" | "Guinea" | "Mali"
        | "Niger" | "Nigeria" | "Senegal" | "Sierra Leone" => WestAfrica,
        "Angola"
        | "Congo"
        | "Democratic Republic of the Congo"
        | "Ethiopia"
        | "Kenya"
        | "Madagascar"
        | "Mauritius"
        | "Mozambique"
        | "South Africa"
        | "Tanzania"
        | "Uganda"
        | "Zambia"
        | "Zimbabwe" => SouthernAfrica,
        // "Syria/Turkey" is Antioch.
        "Afghanistan" | "Algeria" | "Algiers" | "Armenia" | "Azerbaijan" | "Egypt" | "Georgia"
        | "Iran" | "Iraq" | "Israel" | "Jordan" | "Kuwait" | "Lebanon" | "Libya" | "Mauritania"
        | "Morocco" | "Oman" | "Palestine" | "Saudi Arabia" | "Sudan" | "Syria"
        | "Syria/Turkey" | "Tunisia" | "Turkey" | "Yemen" => MiddleEast,
        "Kazakhstan" | "Kyrgyzstan" | "Mongolia" | "Tajikistan" | "Turkmenistan" | "Uzbekistan" => {
            Steppe
        }
        "India" | "Pakistan" => NorthIndia,
        "Bangladesh" => Bengal,
        "Sri Lanka" => SouthIndia,
        "Nepal" => Himalaya,
        "China" | "Taiwan" => China,
        "Dem. People's Republic of Korea" | "Japan" | "Republic of Korea" => JapanKorea,
        "Cambodia" | "Lao People's Democratic Republic" | "Myanmar" | "Thailand" | "Vietnam" => {
            SoutheastAsia
        }
        "Brunei" | "Indonesia" | "Malaysia" | "Philippines" | "Singapore" => IslandSoutheastAsia,
        "Austria" | "Belgium" | "Britain" | "Denmark" | "Finland" | "France" | "Germany"
        | "Ireland" | "Netherlands" | "Norway" | "Sweden" | "Switzerland" | "United Kingdom"
        | "Wales" => NorthernEurope,
        "Albania" | "Cyprus" | "Greece" | "Italy" | "Malta" | "Portugal" | "Spain" => Mediterranean,
        "Belarus"
        | "Bosnia and Herzegovina"
        | "Bulgaria"
        | "Crimea"
        | "Croatia"
        | "Czech Republic"
        | "Estonia"
        | "Hungary"
        | "Latvia"
        | "Lithuania"
        | "Poland"
        | "Republic of Moldova"
        | "Romania"
        | "Russian Federation"
        | "Serbia"
        | "Slovakia"
        | "Slovenia"
        | "Ukraine" => EasternEurope,
        "Canada" | "United States of America" => NorthAmerica,
        "Belize" | "El Salvador" | "Guatemala" | "Honduras" | "Mexico" | "Nicaragua" | "Panama" => {
            CentralAmerica
        }
        "Cuba"
        | "Dominican Republic"
        | "Guyana"
        | "Haiti"
        | "Jamaica"
        | "Puerto Rico"
        | "Suriname"
        | "Trinidad and Tobago" => Caribbean,
        "Bolivia" | "Colombia" | "Ecuador" | "Peru" => Andes,
        "Brazil" => Brazil,
        "Argentina" | "Chile" | "Paraguay" | "Uraguay" | "Venezuela" => Plains,
        "Australia" => Australia,
        "New Zealand" => Pacific,
        _ => return None,
    })
}

/// The parts told by their bounds, whose nearest cities are of another world.
fn outlying(geo: GeoDir) -> Option<WorldPart> {
    let (lat, lon) = geo_to_latlon(geo);
    if is_inuit(lat, lon) {
        Some(WorldPart::Inuit)
    } else if lat >= 72.0 || lat <= -60.0 {
        Some(WorldPart::Ice)
    } else if is_australia(lat, lon) {
        Some(WorldPart::Australia)
    } else {
        is_pacific(lat, lon).then_some(WorldPart::Pacific)
    }
}

/// Greenland, as far as Iceland; Canada north of the trees, with Labrador's coast; Alaska's north
/// and west.
fn is_inuit(lat: f64, lon: f64) -> bool {
    // Each reaches from a southern edge to the pole, between two longitudes.
    const NORTH_OF: [(f64, std::ops::Range<f64>); 7] = [
        (59.0, -58.0..-27.0),
        (67.5, -75.0..-12.0),
        (60.0, -100.0..-60.0),
        (57.0, -80.0..-60.0),
        (67.0, -141.0..-60.0),
        (67.5, -168.5..-141.0),
        (59.0, -168.5..-160.0),
    ];
    let within = |(south, lons): &(f64, std::ops::Range<f64>)| lat > *south && lons.contains(&lon);
    NORTH_OF.iter().any(within)
}

/// Australia short of Timor and New Guinea, but for Cape York, which reaches between them.
fn is_australia(lat: f64, lon: f64) -> bool {
    let cape_york = (141.5..143.5).contains(&lon) && lat < -10.5;
    (112.5..154.5).contains(&lon) && lat > -45.0 && (lat < -11.1 || cape_york)
}

/// New Guinea's east and Melanesia; Micronesia; and the open ocean's islands with New Zealand and
/// Hawaii, short of the Americas' coasts and their own islands.
fn is_pacific(lat: f64, lon: f64) -> bool {
    (141.0..=180.0).contains(&lon) && (-11.5..20.0).contains(&lat)
        || (132.0..141.0).contains(&lon) && (1.5..20.0).contains(&lat)
        || lon >= 160.0 && (-50.0..30.0).contains(&lat)
        || lon < -130.0 && (-50.0..30.0).contains(&lat)
        || lon < -100.0 && (-50.0..5.0).contains(&lat)
}

/// The part of the world `geo` lies in at `age`.
pub fn world_part(geo: GeoDir, age: YearsBp) -> WorldPart {
    if age > FIRST_PEOPLE_YEARS {
        return WorldPart::Beasts;
    }
    if age.date() < OWN_MUSIC_FROM {
        return WorldPart::FirstPeople;
    }
    let part = outlying(geo).unwrap_or_else(|| by_nearest_city(geo));
    if indigenous_americas(geo, age) {
        first_there(part, geo)
    } else {
        part
    }
}

/// `part` while its own peoples hold it, if it has a music for them.
fn first_there(part: WorldPart, geo: GeoDir) -> WorldPart {
    use WorldPart::*;
    match part {
        NorthAmerica => NorthAmericaFirst,
        CentralAmerica => MesoamericaFirst,
        Caribbean | Andes | Brazil | Plains if in_the_andes(geo) => AndesFirst,
        Caribbean | Andes | Brazil | Plains => LowlandsFirst,
        part => part,
    }
}

/// Whether `geo` is in the Andes or on the coast below them, from the Muisca's country to the
/// Atacama's: west of where the forest or the Chaco begins.
fn in_the_andes(geo: GeoDir) -> bool {
    let (lat, lon) = geo_to_latlon(geo);
    let foot = match lat {
        2.0..8.0 => -73.0,
        -11.0..2.0 => -76.0,
        -14.5..-11.0 => -71.0,
        -28.0..-14.5 => -65.0,
        _ => return false,
    };
    lon < foot
}

/// The part the nearest of today's recorded cities belongs to, or the piece of its country `geo`
/// lies in.
fn by_nearest_city(geo: GeoDir) -> WorldPart {
    let country = shipped_cities()
        .iter()
        .filter(|c| c.people_at(YearsBp(0.0)).is_some_and(|people| people > 0.0))
        .max_by(|a, b| a.centre.0.dot(geo.0).total_cmp(&b.centre.0.dot(geo.0)))
        .map_or("", |c| c.country.as_str());
    // Every recorded city's country is in the table (tested).
    within(country, geo)
        .or_else(|| of_country(country))
        .unwrap_or(WorldPart::FirstPeople)
}

/// The part that the piece of `country` round `geo` belongs to, where it isn't the country's own.
fn within(country: &str, geo: GeoDir) -> Option<WorldPart> {
    use WorldPart::*;
    let (lat, lon) = geo_to_latlon(geo);
    match country {
        // Past the Urals; South Sudan.
        "Russian Federation" if lon > 60.0 || lon < -160.0 => Some(Steppe),
        "Sudan" if lat < 10.0 => Some(SouthernAfrica),
        "China" => within_china(lat, lon),
        "Bangladesh" | "India" | "Nepal" | "Pakistan" if above_the_ganges(lat, lon) => {
            Some(Himalaya)
        }
        "India" => within_india(lat, lon),
        "Argentina" | "Chile" | "Colombia" => within_south_america(country, lat, lon),
        _ => None,
    }
}

/// The Uyghurs' and Inner Mongolia's dry north-west, and Tibet.
fn within_china(lat: f64, lon: f64) -> Option<WorldPart> {
    if lon < 97.0 && lat > 36.0 || lat > 41.5 && lon < 112.0 {
        Some(WorldPart::Steppe)
    } else {
        (lon < 98.0 && lat > 27.0).then_some(WorldPart::Himalaya)
    }
}

/// The south, and the east with Odisha.
fn within_india(lat: f64, lon: f64) -> Option<WorldPart> {
    if lat < 16.0 || lat < 18.5 && lon > 77.0 {
        Some(WorldPart::SouthIndia)
    } else {
        (lon > 86.2 || lon > 84.0 && lat < 22.0).then_some(WorldPart::Bengal)
    }
}

/// Colombia's Caribbean coast and eastern plains, and the Andes' south.
fn within_south_america(country: &str, lat: f64, lon: f64) -> Option<WorldPart> {
    match country {
        "Colombia" if lat > 9.0 => Some(WorldPart::Caribbean),
        "Colombia" if lon > -72.0 => Some(WorldPart::Plains),
        "Argentina" if lat > -28.0 && lon < -64.0 => Some(WorldPart::Andes),
        "Chile" if lat > -28.0 => Some(WorldPart::Andes),
        _ => None,
    }
}

/// Whether a place in South Asia is in the Himalaya rather than on the plains below: north of the
/// line where the foothills begin.
fn above_the_ganges(lat: f64, lon: f64) -> bool {
    const FOOTHILLS: [(f64, f64); 7] = [
        (74.0, 33.0),
        (76.0, 32.1),
        (78.0, 30.4),
        (80.0, 29.2),
        (84.0, 27.5),
        (87.0, 26.8),
        (97.0, 27.5),
    ];
    let foot = FOOTHILLS.windows(2).find_map(|w| {
        let ((west, a), (east, b)) = (w[0], w[1]);
        (west..east)
            .contains(&lon)
            .then(|| a + (b - a) * (lon - west) / (east - west))
    });
    lat > foot.unwrap_or(35.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    fn part(lat: f64, lon: f64, year: i32) -> WorldPart {
        world_part(latlon_to_geo(lat, lon), YearsBp::of_year(year))
    }

    #[test]
    fn every_modern_citys_country_has_a_part() {
        let missing: std::collections::BTreeSet<_> = shipped_cities()
            .iter()
            .filter(|c| c.people_at(YearsBp(0.0)).is_some_and(|p| p > 0.0))
            .filter(|c| of_country(&c.country).is_none())
            .map(|c| (c.country.as_str(), c.name.as_str()))
            .collect();
        assert!(missing.is_empty(), "no part for {missing:?}");
    }

    #[test]
    fn places_are_in_their_own_part_of_the_world() {
        use WorldPart::*;
        for (place, lat, lon, want) in [
            ("Bamako", 12.64, -8.0, WestAfrica),
            ("the Aïr", 18.0, 8.5, WestAfrica),
            ("Serengeti", -2.3, 34.8, SouthernAfrica),
            ("the Kalahari", -23.0, 22.0, SouthernAfrica),
            ("Antananarivo", -18.9, 47.5, SouthernAfrica),
            ("Lalibela", 12.03, 39.04, SouthernAfrica),
            ("Cairo", 30.04, 31.24, MiddleEast),
            ("Fez", 34.03, -5.0, MiddleEast),
            ("Isfahan", 32.65, 51.67, MiddleEast),
            ("Istanbul", 41.01, 28.97, MiddleEast),
            ("Samarkand", 39.65, 66.96, Steppe),
            ("Ulaanbaatar", 47.92, 106.92, Steppe),
            ("Lake Baikal", 53.5, 108.0, Steppe),
            ("Kashgar", 39.47, 75.99, Steppe),
            ("Varanasi", 25.32, 83.01, NorthIndia),
            ("Lahore", 31.55, 74.34, NorthIndia),
            ("Karachi", 24.86, 67.01, NorthIndia),
            ("Mumbai", 19.08, 72.88, NorthIndia),
            ("Patna", 25.6, 85.1, NorthIndia),
            ("Kolkata", 22.57, 88.36, Bengal),
            ("Dhaka", 23.81, 90.41, Bengal),
            ("Guwahati", 26.14, 91.74, Bengal),
            ("Puri", 19.81, 85.83, Bengal),
            ("Chennai", 13.08, 80.27, SouthIndia),
            ("Hampi", 15.34, 76.46, SouthIndia),
            ("Hyderabad", 17.39, 78.49, SouthIndia),
            ("Kandy", 7.29, 80.63, SouthIndia),
            ("Kathmandu", 27.72, 85.32, Himalaya),
            ("Srinagar", 34.08, 74.8, Himalaya),
            ("Thimphu", 27.47, 89.64, Himalaya),
            ("Lhasa", 29.65, 91.1, Himalaya),
            ("Beijing", 39.9, 116.4, China),
            ("Guilin", 25.27, 110.29, China),
            ("Taipei", 25.03, 121.57, China),
            ("Kyoto", 35.01, 135.77, JapanKorea),
            ("Seoul", 37.57, 126.98, JapanKorea),
            ("Bagan", 21.17, 94.86, SoutheastAsia),
            ("Angkor", 13.41, 103.87, SoutheastAsia),
            ("Hanoi", 21.03, 105.85, SoutheastAsia),
            ("Yogyakarta", -7.8, 110.36, IslandSoutheastAsia),
            ("Manila", 14.6, 120.98, IslandSoutheastAsia),
            ("London", 51.5, -0.12, NorthernEurope),
            ("Paris", 48.86, 2.35, NorthernEurope),
            ("Iceland", 64.8, -18.5, NorthernEurope),
            ("Bergen", 60.39, 5.32, NorthernEurope),
            ("Rome", 41.9, 12.48, Mediterranean),
            ("Athens", 37.98, 23.73, Mediterranean),
            ("Granada", 37.18, -3.6, Mediterranean),
            ("Kyiv", 50.45, 30.52, EasternEurope),
            ("Moscow", 55.75, 37.62, EasternEurope),
            ("Kraków", 50.06, 19.94, EasternEurope),
            ("New York", 40.75, -73.98, NorthAmerica),
            ("the Yukon", 63.0, -138.0, NorthAmerica),
            ("Fairbanks", 64.84, -147.72, NorthAmerica),
            ("Mexico City", 19.43, -99.13, CentralAmerica),
            ("Costa Rica", 9.93, -84.08, CentralAmerica),
            ("Havana", 23.13, -82.38, Caribbean),
            ("Martinique", 14.6, -61.07, Caribbean),
            ("Cartagena", 10.39, -75.48, Caribbean),
            ("Bogotá", 4.71, -74.07, Andes),
            ("Cusco", -13.53, -71.97, Andes),
            ("Jujuy", -24.19, -65.3, Andes),
            ("Manaus", -3.12, -60.02, Brazil),
            ("Rio de Janeiro", -22.91, -43.17, Brazil),
            ("the Llanos", 7.5, -68.5, Plains),
            ("Buenos Aires", -34.6, -58.38, Plains),
            ("Santiago", -33.45, -70.67, Plains),
            ("Patagonia", -49.3, -73.0, Plains),
            ("Uluru", -25.34, 131.03, Australia),
            ("Hobart", -42.88, 147.33, Australia),
            ("Darwin", -12.46, 130.84, Australia),
            ("Kupang", -10.17, 123.6, IslandSoutheastAsia),
            ("Fiji", -17.8, 178.0, Pacific),
            ("Samoa", -13.8, -172.1, Pacific),
            ("Hawaii", 19.6, -155.5, Pacific),
            ("Rapa Nui", -27.12, -109.35, Pacific),
            ("New Zealand", -41.29, 174.78, Pacific),
            ("the Sepik", -4.2, 143.0, Pacific),
            ("Ilulissat", 69.22, -51.1, Inuit),
            ("Nuuk", 64.18, -51.72, Inuit),
            ("Ittoqqortoormiit", 70.48, -21.96, Inuit),
            ("Iqaluit", 63.75, -68.52, Inuit),
            ("Kuujjuaq", 58.1, -68.4, Inuit),
            ("Tuktoyaktuk", 69.45, -133.04, Inuit),
            ("Utqiagvik", 71.29, -156.79, Inuit),
            ("McMurdo", -77.85, 166.67, Ice),
            ("Svalbard", 78.22, 15.65, Ice),
        ] {
            assert_eq!(part(lat, lon, 2026), want, "{place}");
        }
    }

    #[test]
    fn the_americas_change_hands() {
        use WorldPart::*;
        for (place, lat, lon, year, want) in [
            ("Cahokia", 38.66, -90.06, 1100, NorthAmericaFirst),
            ("Manhattan", 40.75, -73.98, 1526, NorthAmericaFirst),
            ("Manhattan", 40.75, -73.98, 1776, NorthAmerica),
            ("Cusco", -13.53, -71.97, 1450, AndesFirst),
            ("Quito", -0.18, -78.47, 1450, AndesFirst),
            ("Tiwanaku", -16.55, -68.67, 900, AndesFirst),
            ("Marajó", -0.9, -49.5, 1000, LowlandsFirst),
            ("Iquitos", -3.75, -73.25, 1450, LowlandsFirst),
            ("the Pampas", -36.0, -61.0, 1450, LowlandsFirst),
            ("Hispaniola", 18.8, -70.5, 1450, LowlandsFirst),
            ("Chichén Itzá", 20.68, -88.57, 900, MesoamericaFirst),
            ("Cusco", -13.53, -71.97, 1857, Andes),
            ("Iqaluit", 63.75, -68.52, 1450, Inuit),
            ("Iqaluit", 63.75, -68.52, 1950, Inuit),
        ] {
            assert_eq!(part(lat, lon, year), want, "{place} in {year}");
        }
    }

    #[test]
    fn long_ago_one_music_plays_everywhere() {
        use WorldPart::*;
        for (lat, lon) in [(30.0, 31.0), (40.0, -90.0), (-25.0, 131.0), (80.0, 0.0)] {
            let geo = latlon_to_geo(lat, lon);
            let at = |years| world_part(geo, YearsBp(years));
            assert_eq!(at(6_000.0), FirstPeople);
            assert_eq!(at(300_000.0), FirstPeople);
            assert_eq!(at(320_000.0), Beasts);
            assert_eq!(at(66e6), Beasts);
        }
        assert_eq!(part(30.0, 31.0, -3000), MiddleEast);
        assert_eq!(part(30.0, 31.0, -3500), FirstPeople);
    }
}
