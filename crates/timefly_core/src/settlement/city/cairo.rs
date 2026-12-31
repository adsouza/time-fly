//! Historic Cairo (UNESCO World Heritage property #89: al-Qahira, Citadel, Northern Cemetery,
//! and Fustat/Old Cairo), "City of a Thousand Minarets" mosque density, and Khedivial Downtown
//! modernization boundaries.

use crate::deep_time::YearCe;
/// First calendar year CE of Fatimid al-Qahira's dense mosque skyline.
pub const THOUSAND_MINARETS_FROM_CE: YearCe = YearCe(970.0);
/// First calendar year CE of Khedive Ismail's Haussmannian Downtown Cairo west of the Khalij.
pub const KHEDIVIAL_DOWNTOWN_FROM_CE: YearCe = YearCe(1870.0);
/// Probability that an eligible Historic Cairo district hosts a neighbourhood mosque.
pub const CAIRO_MOSQUE_SHARE: f64 = 0.62;

const CAIRO_ISLAMIC_CORE: (f64, f64) = (30.0405, 31.2605);
const CAIRO_ISLAMIC_CORE_KM: f64 = 1.85;
const CAIRO_FUSTAT_CORE: (f64, f64) = (30.0080, 31.2320);
const CAIRO_FUSTAT_CORE_KM: f64 = 0.85;

fn dist_km(lat: f64, lon: f64, centre: (f64, f64)) -> f64 {
    let east_km = 111.2 * centre.0.to_radians().cos();
    ((lat - centre.0) * 111.2).hypot((lon - centre.1) * east_km)
}

/// Whether `(lat, lon)` lies inside UNESCO Historic Cairo (Fatimid al-Qahira, Ayyubid walls,
/// Citadel, Ibn Tulun, Northern Cemetery, or Old Cairo / Fustat), excluding Khedivial Downtown.
pub fn in_cairo_historic_core(lat: f64, lon: f64) -> bool {
    if dist_km(lat, lon, CAIRO_FUSTAT_CORE) < CAIRO_FUSTAT_CORE_KM {
        return true;
    }
    if dist_km(lat, lon, CAIRO_ISLAMIC_CORE) < CAIRO_ISLAMIC_CORE_KM {
        // Keep Khedivial Downtown (west of Port Said Street / Khalij al-Misri, north of Sayyida
        // Zaynab) outside the medieval mud/limestone medina core.
        return !(lat >= 30.036 && lon < 31.247);
    }
    false
}

/// Whether `(lat, lon)` lies inside Khedive Ismail's 19th-century Downtown Cairo (Tahrir,
/// Qasr al-Nil, Talat Harb, Azbakiyya).
pub fn in_cairo_khedivial_downtown(lat: f64, lon: f64) -> bool {
    (30.038..=30.058).contains(&lat) && (31.231..=31.247).contains(&lon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn historic_core_and_khedivial_boundaries_match_cairo_monuments() {
        for (name, lat, lon) in [
            ("Al-Azhar Mosque", 30.0457, 31.2627),
            ("Citadel of Saladin", 30.0287, 31.2599),
            ("Sultan Hassan", 30.0321, 31.2564),
            ("Qalawun / Bayn al-Qasrayn", 30.0496, 31.2610),
            ("Bab al-Futuh / Al-Hakim", 30.0545, 31.2637),
            ("Bab Zuwayla / Al-Mu'ayyad", 30.0428, 31.2578),
            ("Ibn Tulun", 30.0289, 31.2494),
            ("Northern Cemetery / Qaytbay", 30.0440, 31.2749),
            ("Mosque of Amr", 30.0101, 31.2331),
            ("Babylon Fortress", 30.0054, 31.2302),
        ] {
            assert!(
                in_cairo_historic_core(lat, lon),
                "{name} should be inside Historic Cairo"
            );
            assert!(
                !in_cairo_khedivial_downtown(lat, lon),
                "{name} should not be in Khedivial Downtown"
            );
        }

        // Egyptian Museum / Tahrir Square sits in Khedivial Downtown.
        assert!(in_cairo_khedivial_downtown(30.0478, 31.2336));
        assert!(!in_cairo_historic_core(30.0478, 31.2336));

        // Cairo Tower (Gezira) and Giza lie outside both.
        for (name, lat, lon) in [
            ("Cairo Tower", 30.0458, 31.2244),
            ("Giza", 29.9792, 31.1342),
        ] {
            assert!(!in_cairo_historic_core(lat, lon), "{name}");
            assert!(!in_cairo_khedivial_downtown(lat, lon), "{name}");
        }
    }
}
