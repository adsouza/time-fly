//! Historic Damascus urban zones: the classical Hellenistic/Roman walled grid, the UNESCO
//! Walled Old City (Umayyad Mosque, Citadel, Azem Palace, Khan As'ad Pasha, Bab Sharqi), and the
//! late-Ottoman/Mandate modern boulevards west of the Citadel (Marjeh, Hejaz Railway, Tekkiye).

use crate::deep_time::YearCe;
/// First calendar year CE of the Hellenistic planned grid (Seleucid/Ptolemaic Damascus).
pub const CLASSICAL_FROM_CE: YearCe = YearCe(-332.0);
/// Roman annexation of Syria by Pompey (64 BCE).
pub const ROMAN_FROM_CE: YearCe = YearCe(-64.0);
/// End of Byzantine rule in Damascus (636 CE).
pub const CLASSICAL_UNTIL_CE: YearCe = YearCe(636.0);
/// First calendar year CE of Umayyad Damascus's dense mosque skyline.
pub const HISTORIC_MOSQUES_FROM_CE: YearCe = YearCe(705.0);
/// Probability that an eligible Old City Damascus district hosts a neighbourhood mosque.
pub const DAMASCUS_MOSQUE_SHARE: f64 = 0.50;
/// First calendar year CE of the late-Ottoman and Mandate boulevards west of the Citadel.
pub const MANDATE_NEW_TOWN_FROM_CE: YearCe = YearCe(1900.0);

/// Whether `(lat, lon)` lies inside UNESCO Walled Old City Damascus (Property #20).
pub fn in_damascus_old_city(lat: f64, lon: f64) -> bool {
    (33.5050..=33.5148).contains(&lat) && (36.3008..=36.3185).contains(&lon)
}

/// Whether `(lat, lon)` lies inside Damascus's late-Ottoman and Mandate boulevards west of the
/// Citadel (Marjeh, Hejaz Railway Station, Tekkiye Sulaymaniyya, Salihiyya / Abu Rummaneh).
pub fn in_damascus_modern_boulevards(lat: f64, lon: f64) -> bool {
    (33.5080..=33.5230).contains(&lat) && (36.2830..=36.3008).contains(&lon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damascus_zones_match_historic_monuments() {
        for (name, lat, lon) in [
            ("Umayyad Mosque", 33.51139, 36.30667),
            ("Citadel of Damascus", 33.5118, 36.3020),
            ("Azem Palace", 33.5099, 36.3073),
            ("Khan As'ad Pasha", 33.5092, 36.3052),
            ("Bab Sharqi", 33.5094, 36.3177),
        ] {
            assert!(
                in_damascus_old_city(lat, lon),
                "{name} should be in Old City Damascus"
            );
            assert!(
                !in_damascus_modern_boulevards(lat, lon),
                "{name} should not be in modern boulevards"
            );
        }

        // Tekkiye Sulaymaniyya & Hejaz Railway Station lie in the western boulevard quarter.
        assert!(in_damascus_modern_boulevards(33.5125, 36.2914));
        assert!(in_damascus_modern_boulevards(33.5123, 36.2966));
        assert!(!in_damascus_old_city(33.5125, 36.2914));

        // Outside Damascus
        assert!(!in_damascus_old_city(36.20, 37.16));
        assert!(!in_damascus_modern_boulevards(36.20, 37.16));
    }
}
