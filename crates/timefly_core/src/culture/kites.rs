//! Geographic extent and dates of documented kite traditions.
use crate::deep_time::YearsBp;
use std::sync::LazyLock;
// See data/culture/kites.md for the historical evidence and geographic limits.
// Index the edges once so a roof only tests crossings in its latitude band.
#[derive(serde::Deserialize)]
struct Tradition {
    start_ce: i32,
    rings: Vec<Vec<[f64; 2]>>,
}

struct Band {
    start_ce: i32,
    west: f64,
    east: f64,
    edges: Vec<[[f64; 2]; 2]>,
}

type Atlas = std::collections::BTreeMap<i32, Vec<Band>>;
static ATLAS: LazyLock<Atlas> = LazyLock::new(|| {
    let countries: std::collections::BTreeMap<String, Tradition> =
        serde_json::from_str(include_str!("../../../../data/culture/kites.json"))
            .expect("the shipped kite traditions parse");
    let mut atlas = Atlas::new();
    for country in countries.values() {
        for ring in &country.rings {
            assert_eq!(ring.first(), ring.last());
            let mut bands = std::collections::BTreeMap::new();
            for pair in ring.windows(2) {
                let [[x, y], [u, v]] = [pair[0], pair[1]];
                for lat in y.min(v).floor() as i32..=y.max(v).floor() as i32 {
                    let band = bands.entry(lat).or_insert_with(|| Band {
                        start_ce: country.start_ce,
                        west: x,
                        east: x,
                        edges: Vec::new(),
                    });
                    band.west = band.west.min(x).min(u);
                    band.east = band.east.max(x).max(u);
                    band.edges.push([pair[0], pair[1]]);
                }
            }
            for (lat, band) in bands {
                atlas.entry(lat).or_default().push(band);
            }
        }
    }
    atlas
});

/// Whether the documented tradition covers this place at the given game age.
pub fn eligible(lat: f64, lon: f64, age: YearsBp) -> bool {
    let year = age.calendar_year();
    ATLAS.get(&(lat.floor() as i32)).is_some_and(|bands| {
        bands.iter().any(|band| {
            year >= f64::from(band.start_ce)
                && (band.west..=band.east).contains(&lon)
                && band
                    .edges
                    .iter()
                    .filter(|&&[[x, y], [u, v]]| {
                        (y > lat) != (v > lat) && lon < x + (lat - y) * (u - x) / (v - y)
                    })
                    .count()
                    % 2
                    == 1
        })
    })
}

/// Fast rejection for a geographic query box before visiting individual points.
pub fn might_overlap(lat: f64, lon: f64, lat_margin: f64, lon_margin: f64, age: YearsBp) -> bool {
    let year = age.calendar_year();
    ATLAS
        .range((lat - lat_margin).floor() as i32..=(lat + lat_margin).floor() as i32)
        .flat_map(|(_, bands)| bands)
        .any(|b| {
            year >= f64::from(b.start_ce)
                && lon >= b.west - lon_margin
                && lon <= b.east + lon_margin
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_tradition_starts_at_its_own_cutoff() {
        for (city, lat, lon, year) in [
            ("Kabul", 34.55, 69.21, 1900),
            ("Dhaka", 23.81, 90.41, 1740),
            ("Santiago", -33.45, -70.67, 1800),
            ("Kaifeng", 34.8, 114.3, 1000),
            ("London", 51.51, -0.12, 1801),
            ("Delhi", 28.61, 77.21, 1300),
            ("Tokyo", 35.68, 139.69, 1656),
            ("Seoul", 37.56, 126.98, 1776),
            ("Pyongyang", 39.04, 125.76, 1776),
            ("Lahore", 31.55, 74.34, 1839),
            ("Bangkok", 13.75, 100.5, 1703),
        ] {
            assert!(eligible(lat, lon, YearsBp::of_year(year)), "{city}");
            assert!(!eligible(lat, lon, YearsBp::of_year(year - 1)), "{city}");
        }
    }
    #[test]
    fn nearby_countries_and_sea_stay_clear() {
        for (lat, lon) in [
            (38.56, 68.77),
            (48.86, 2.35),
            (35., 145.8),
            (27.7, 85.32),
            (0., 0.),
        ] {
            assert!(!eligible(lat, lon, YearsBp::of_year(2026)));
        }
    }
}
