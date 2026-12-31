//! Historic Alexandria urban zones: the classical Ptolemaic/Roman stone polis, the Ottoman
//! Turkish Town (Anfushi / Terbana / Abu al-Abbas al-Mursi isthmus quarter), and the 19th-century
//! Belle Époque Eastern Harbour Corniche / Mansheya / Ramleh downtown.

use crate::deep_time::YearCe;
/// Foundation of Alexandria by Alexander the Great.
pub const HELLENISTIC_ROMAN_FROM_CE: YearCe = YearCe(-331.0);
/// Roman annexation of Egypt under Augustus (30 BCE).
pub const ROMAN_FROM_CE: YearCe = YearCe(-30.0);
/// End of Byzantine rule in Alexandria (641 CE).
pub const HELLENISTIC_ROMAN_UNTIL_CE: YearCe = YearCe(641.0);
/// First calendar year CE of the Europeanized Corniche / Mansheya / Ramleh downtown.
pub const CORNICHE_BELLE_EPOQUE_FROM_CE: YearCe = YearCe(1860.0);

const ALEXANDRIA_ANCIENT_CENTRE: (f64, f64) = (31.1980, 29.9050);
const ALEXANDRIA_ANCIENT_KM: f64 = 3.5;

fn dist_km(lat: f64, lon: f64, centre: (f64, f64)) -> f64 {
    let east_km = 111.2 * centre.0.to_radians().cos();
    ((lat - centre.0) * 111.2).hypot((lon - centre.1) * east_km)
}

/// Whether `(lat, lon)` lies inside ancient Ptolemaic and Roman Alexandria (including Pharos,
/// the Royal Quarter, Caesareum, Kom el-Dikka, and Rhakotis/Serapeum).
pub fn in_alexandria_ancient_city(lat: f64, lon: f64) -> bool {
    dist_km(lat, lon, ALEXANDRIA_ANCIENT_CENTRE) < ALEXANDRIA_ANCIENT_KM
}

/// Whether `(lat, lon)` lies inside the historic Ottoman Turkish Town on the isthmus (Anfushi,
/// Gumruk, Terbana, and Abu al-Abbas al-Mursi).
pub fn in_alexandria_turkish_town(lat: f64, lon: f64) -> bool {
    (31.1995..=31.2115).contains(&lat) && (29.8740..=29.8905).contains(&lon)
}

/// Whether `(lat, lon)` lies inside the 19th-century Belle Époque downtown (Mansheya, Ramleh,
/// Attarine, Kom el-Dikka, and Eastern Harbour Corniche).
pub fn in_alexandria_corniche_downtown(lat: f64, lon: f64) -> bool {
    (31.1920..=31.2100).contains(&lat) && (29.8905..=29.9180).contains(&lon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alexandria_zones_match_historic_monuments() {
        for (name, lat, lon) in [
            ("Pharos / Qaitbay", 31.2139, 29.8856),
            ("Royal Library", 31.2045, 29.9052),
            ("Caesareum", 31.2007, 29.8996),
            ("Kom el-Dikka", 31.1947, 29.9042),
            ("Bibliotheca Alexandrina", 31.20889, 29.90917),
        ] {
            assert!(
                in_alexandria_ancient_city(lat, lon),
                "{name} should be in ancient Alexandria"
            );
        }

        // Ottoman Turkish Town (Anfushi / Terbana / Abu al-Abbas al-Mursi)
        assert!(in_alexandria_turkish_town(31.2008, 29.8872));
        assert!(in_alexandria_turkish_town(31.2056, 29.8820));
        assert!(!in_alexandria_corniche_downtown(31.2056, 29.8820));

        // Belle Époque Corniche / Mansheya / Ramleh
        assert!(in_alexandria_corniche_downtown(31.2007, 29.8996));
        assert!(in_alexandria_corniche_downtown(31.1947, 29.9042));
        assert!(in_alexandria_corniche_downtown(31.20889, 29.90917));
        assert!(!in_alexandria_turkish_town(31.2007, 29.8996));

        // Ras el-Tin and Cairo lie outside Turkish Town and Corniche Downtown.
        assert!(!in_alexandria_turkish_town(31.1997, 29.8702));
        assert!(!in_alexandria_ancient_city(30.0494, 31.2602));
    }
}
