//! Where people bathe in public in no more than a swimsuit.

/// Coasts where hardly anybody bathes in no more than a swimsuit in public, as south, north, west
/// and east (degrees), and the coasts among those where people do.
const MODEST: [[f64; 4]; 3] = [
    // Arabia, Egypt, the Levant and Iran.
    [12.0, 37.8, 29.0, 61.6],
    // From Pakistan to Myanmar.
    [5.0, 27.0, 61.6, 94.5],
    // The Horn of Africa.
    [-1.5, 18.5, 37.0, 51.5],
];
const EASY: [[f64; 4]; 9] = [
    // Turkey and Cyprus.
    [34.5, 37.8, 26.0, 36.2],
    // Lebanon and Israel.
    [31.2, 34.7, 34.2, 36.0],
    // Eilat, Aqaba and the Sinai's resorts.
    [27.6, 29.7, 34.2, 35.1],
    // Hurghada.
    [26.6, 27.6, 33.5, 34.2],
    // Dubai and Abu Dhabi.
    [24.2, 25.6, 54.0, 55.7],
    // Goa.
    [14.8, 15.9, 73.6, 74.2],
    // Sri Lanka and the Maldives.
    [5.0, 9.9, 79.6, 82.0],
    [-1.0, 7.3, 72.5, 74.0],
    // The Caspian's other shore is no beach of theirs.
    [37.0, 37.8, 48.9, 54.0],
];

/// Whether people bathe at a place (degrees) in swimsuits, by its beaches and its pools.
pub fn bathed_in(lat: f64, lon: f64) -> bool {
    let inside = |[south, north, west, east]: &[f64; 4]| {
        (*south..*north).contains(&lat) && (*west..*east).contains(&lon)
    };
    !MODEST.iter().any(inside) || EASY.iter().any(inside)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_bathe_in_rio_and_dubai_but_not_in_karachi() {
        assert!(bathed_in(-22.97, -43.18) && bathed_in(25.2, 55.27));
        assert!(!bathed_in(24.86, 67.0) && !bathed_in(24.7, 46.7));
    }
}
