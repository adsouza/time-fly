//! Toronto's slab apartments: the long brick and concrete blocks of rented flats, a balcony to
//! nearly every room, that went up over the whole city in the boom of the 1960s and 1970s
//! ([Tower Renewal](https://towerrenewal.com/torontos-towers-make-city-a-unique/)). A survey tells
//! a building's size but not its walls, so a slab is known by its proportions and by where it
//! stands: the offices and condominiums of downtown and of the newer centres are glass.

/// The storey of a slab (m), as the walls' windows are set out.
const STOREY_M: f32 = 3.1;
/// How many storeys a slab has: always an even number, so that few meshes draw them all.
pub const STOREYS: [usize; 2] = [10, 36];
/// How long and how deep (m) a slab is, and how much longer than deep.
const LONG_M: [f64; 2] = [38.0, 112.0];
const DEEP_M: [f64; 2] = [11.0, 31.0];
const LEAST_ASPECT: f64 = 1.9;

/// A rectangle of `[south, north]` by `[west, east]` in degrees.
type Area = [[f64; 2]; 2];

/// Toronto and its inner suburbs.
const METRO: Area = [[43.55, 43.86], [-79.76, -79.12]];
/// Where towers are of glass.
const GLASS: [Area; 6] = [
    // Downtown, from the lake to Bloor Street, and its towers of offices at Yorkville.
    [[43.62, 43.6655], [-79.425, -79.355]],
    [[43.6655, 43.6735], [-79.40, -79.3795]],
    // Humber Bay and Etobicoke's shore.
    [[43.61, 43.635], [-79.49, -79.465]],
    // The centres of North York, Scarborough and Mississauga.
    [[43.753, 43.783], [-79.418, -79.405]],
    [[43.770, 43.782], [-79.265, -79.245]],
    [[43.583, 43.600], [-79.655, -79.630]],
];

fn within([[south, north], [west, east]]: Area, lat: f64, lon: f64) -> bool {
    (south..north).contains(&lat) && (west..east).contains(&lon)
}

/// Whether a building at `lat`, `lon` (degrees), of `half` its sides (m) and `height_m` tall, is
/// a slab.
pub fn stands(lat: f64, lon: f64, half: [f64; 2], height_m: f32) -> bool {
    let [deep, long] = [half[0].min(half[1]) * 2.0, half[0].max(half[1]) * 2.0];
    let is = |range: [f64; 2], v: f64| (range[0]..=range[1]).contains(&v);
    within(METRO, lat, lon)
        && !GLASS.iter().any(|&area| within(area, lat, lon))
        && is(LONG_M, long)
        && is(DEEP_M, deep)
        && long >= deep * LEAST_ASPECT
        && (STOREYS[0] as f32 * STOREY_M - 2.0..=STOREYS[1] as f32 * STOREY_M + 4.0)
            .contains(&height_m)
}

/// The height (m) a slab measured `height_m` tall is drawn: a whole pair of storeys.
pub fn drawn_height_m(height_m: f32) -> f32 {
    let pairs = (height_m / (2.0 * STOREY_M)).round() as usize;
    (2 * pairs).clamp(STOREYS[0], STOREYS[1]) as f32 * STOREY_M
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slabs_stand_over_toronto_but_not_among_its_glass_towers() {
        let slab = |lat, lon| stands(lat, lon, [38.0, 10.0], 60.0);
        for (name, lat, lon) in [
            ("St. James Town", 43.6695, -79.3735),
            ("Thorncliffe Park", 43.7045, -79.3440),
            ("Flemingdon Park", 43.7150, -79.3330),
            ("Crescent Town", 43.6950, -79.2930),
        ] {
            assert!(slab(lat, lon), "{name}");
        }
        for (name, lat, lon) in [
            ("the Financial District", 43.6480, -79.3810),
            ("CityPlace", 43.6400, -79.3950),
            ("North York Centre", 43.7680, -79.4125),
            ("New York", 40.7500, -73.9800),
        ] {
            assert!(!slab(lat, lon), "{name}");
        }
        let at = |half, height| stands(43.7045, -79.344, half, height);
        assert!(at([10.0, 38.0], 60.0), "either way round");
        assert!(!at([20.0, 20.0], 60.0), "a point tower");
        assert!(!at([38.0, 10.0], 12.0), "a walk-up");
        assert!(!at([90.0, 14.0], 60.0), "a hall");
    }

    #[test]
    fn a_slab_has_an_even_number_of_storeys() {
        for height in 29..=115 {
            let drawn = drawn_height_m(height as f32);
            let storeys = (drawn / STOREY_M).round() as usize;
            assert_eq!(storeys % 2, 0);
            assert!((STOREYS[0]..=STOREYS[1]).contains(&storeys));
            assert!((drawn - height as f32).abs() <= 3.6, "{height}: {drawn}");
        }
    }
}
