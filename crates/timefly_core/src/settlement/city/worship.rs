//! Places of worship for cities, suburbs and towns from the early modern era onward
//! ([`WORSHIP_FROM_CE`]): churches, mosques, temples and synagogues, chosen from regional
//! culture polygons and historically mixed zones.

use crate::culture::Regions;
use crate::deep_time::YearCe;
use crate::geo::latlon_to_geo;
use crate::settlement::architecture::Design;
use crate::settlement::model::seed_unit_at;

/// First calendar year CE that modern/recent-past generated cities and towns place
/// regional worship landmarks through this module.
pub const WORSHIP_FROM_CE: YearCe = YearCe(1700.0);

/// Seed stream for choosing a place of worship's faith.
const STREAM_FAITH: u32 = 90;

/// A broad tradition for a place of worship.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Faith {
    Church,
    Mosque,
    Temple,
    Synagogue,
}

/// The temple [`Design`] for `(lat, lon)`: South Asian vimana (south) or shikhara (north),
/// and East/Southeast Asian hall elsewhere (including diaspora).
pub fn temple_design(lat: f64, lon: f64) -> Design {
    if (5.0..=36.0).contains(&lat) && (66.0..=93.0).contains(&lon) {
        if lat < 16.0 {
            Design::Vimana
        } else {
            Design::Shikhara
        }
    } else {
        Design::TempleHall
    }
}

/// The [`Design`] used to draw a place of worship of `faith` at `(lat, lon)`.
pub fn design_for(faith: Faith, lat: f64, lon: f64) -> Design {
    match faith {
        Faith::Church => Design::Chapel,
        Faith::Mosque => Design::Mosque,
        Faith::Temple => temple_design(lat, lon),
        Faith::Synagogue => Design::Synagogue,
    }
}

/// Whether `(lat, lon)` lies inside any of the named culture regions.
fn in_any(regions: &Regions, geo: crate::geo::GeoDir, ids: &[&str]) -> bool {
    ids.iter()
        .any(|id| regions.id(id).is_some_and(|r| regions.contains(r, geo)))
}

/// Picks a faith from `(p_church, p_mosque, p_temple)` cumulative cutoffs (the rest synagogue).
fn pick(draw: f64, p_church: f64, p_mosque: f64, p_temple: f64) -> Faith {
    if draw < p_church {
        Faith::Church
    } else if draw < p_church + p_mosque {
        Faith::Mosque
    } else if draw < p_church + p_mosque + p_temple {
        Faith::Temple
    } else {
        Faith::Synagogue
    }
}

/// Whether `(lat, lon)` lies inside the inclusive latitude/longitude box.
fn in_box(lat: f64, lon: f64, lat_r: [f64; 2], lon_r: [f64; 2]) -> bool {
    (lat_r[0]..=lat_r[1]).contains(&lat) && (lon_r[0]..=lon_r[1]).contains(&lon)
}

/// Share triple `[church, mosque, temple]` for Western regions with a given synagogue share.
fn western_mix(syn: f64, year: YearCe) -> [f64; 3] {
    let mosque = if year >= YearCe(1965.0) { 0.07 } else { 0.01 };
    let temple = if year >= YearCe(1970.0) { 0.04 } else { 0.0 };
    [1.0 - syn - mosque - temple, mosque, temple]
}

/// Faith shares for Muslim-majority regions, if `(lat, lon)` falls inside one.
fn muslim_majority_mix(
    lat: f64,
    lon: f64,
    year: YearCe,
    regions: &Regions,
    geo: crate::geo::GeoDir,
) -> Option<[f64; 3]> {
    // Bangladesh, Malaysia, Turkey/Bosphorus and Pakistan (coastal polygons leave gaps such as
    // Istanbul, and `indus-valley` overlaps Delhi).
    let bangladesh = in_box(lat, lon, [20.5, 26.7], [88.0, 92.7]);
    let malaysia = in_box(lat, lon, [1.0, 7.0], [99.5, 119.0]);
    let turkey = in_box(lat, lon, [36.0, 42.2], [26.0, 44.8]);
    let pakistan = in_box(lat, lon, [23.5, 37.0], [60.5, 74.8]) && !(lat < 29.5 && lon > 71.0);
    let in_muslim_region = bangladesh
        || malaysia
        || turkey
        || pakistan
        || in_any(
            regions,
            geo,
            &[
                "arabia",
                "maghreb",
                "egypt",
                "levant",
                "mesopotamia",
                "persia",
                "anatolia",
                "central-asia",
                "transoxiana",
                "kazakhstan",
                "sahel",
                "western-sahel",
                "swahili-coast",
                "indonesia",
                "java",
            ],
        );
    if !in_muslim_region {
        return None;
    }
    let syn = if year < YearCe(1955.0)
        && (turkey
            || in_any(
                regions,
                geo,
                &["levant", "maghreb", "mesopotamia", "persia", "anatolia"],
            )) {
        0.05
    } else {
        0.0
    };
    let church = if turkey
        || malaysia
        || in_any(regions, geo, &["levant", "egypt", "anatolia", "indonesia"])
    {
        0.08
    } else {
        0.03
    };
    let temple = if bangladesh || malaysia || in_any(regions, geo, &["indonesia", "java"]) {
        0.04
    } else {
        0.0
    };
    let mosque = (1.0_f64 - church - temple - syn).max(0.0);
    Some([church, mosque, temple])
}

/// Faith shares for South, East and Southeast Asia, if `(lat, lon)` falls inside one.
fn asia_pacific_mix(
    lat: f64,
    lon: f64,
    year: YearCe,
    regions: &Regions,
    geo: crate::geo::GeoDir,
) -> Option<[f64; 3]> {
    // Delhi corridor: time-varying mix across pre-Sultanate, Sultanate/Mughal,
    // British Raj, and post-Partition eras.
    if in_box(lat, lon, [28.3, 28.9], [76.8, 77.6]) {
        return Some(if year < YearCe(1193.0) {
            [0.0, 0.0, 1.0]
        } else if year < YearCe(1803.0) {
            [0.0, 0.40, 0.60]
        } else if year < YearCe(1947.0) {
            [0.04, 0.36, 0.60]
        } else {
            [0.04, 0.14, 0.82]
        });
    }
    // India & Sri Lanka (excluding Pakistan/Bangladesh handled above), including coasts like
    // Chennai and Mumbai where the inland polygons leave gaps.
    if in_box(lat, lon, [6.0, 35.5], [68.0, 89.0])
        || in_any(regions, geo, &["india", "south-india", "sri-lanka"])
    {
        return Some([0.07, 0.18, 0.75]);
    }
    if in_any(regions, geo, &["philippines"]) {
        return Some(if lat < 9.5 {
            [0.65, 0.35, 0.0]
        } else {
            [0.90, 0.08, 0.02]
        });
    }
    if !in_any(
        regions,
        geo,
        &[
            "china",
            "japan-and-korea",
            "korea",
            "taiwan",
            "vietnam",
            "thailand",
            "myanmar",
            "laos",
            "southeast-asia",
        ],
    ) {
        return None;
    }
    if in_any(regions, geo, &["korea"]) && year >= YearCe(1950.0) {
        return Some([0.35, 0.01, 0.64]);
    }
    let mosque = if in_any(regions, geo, &["china"]) && lon < 106.0 {
        0.08
    } else if in_any(regions, geo, &["thailand", "myanmar", "southeast-asia"]) {
        0.05
    } else {
        0.01
    };
    let church = if in_any(regions, geo, &["vietnam", "china", "japan-and-korea"]) {
        0.10
    } else {
        0.06
    };
    Some([church, mosque, 1.0 - church - mosque])
}

/// Faith shares for Europe, Africa (non-Sahel), the Americas and Oceania.
fn western_and_europe_mix(
    lat: f64,
    lon: f64,
    year: YearCe,
    regions: &Regions,
    geo: crate::geo::GeoDir,
) -> Option<[f64; 3]> {
    // Balkans, West Africa, East Africa: Christian majority with substantial Muslim minority.
    if in_any(regions, geo, &["balkans", "west-africa", "east-africa"]) {
        return Some([0.72, 0.25, 0.0]);
    }
    // Eastern & Central Europe / Russia: large historic Jewish share before 1945.
    if in_any(
        regions,
        geo,
        &["poland-lithuania", "central-europe", "hungary", "rus"],
    ) {
        let syn = if year < YearCe(1945.0) { 0.12 } else { 0.02 };
        let mosque = if in_any(regions, geo, &["rus"]) {
            0.06
        } else if year >= YearCe(1965.0) {
            0.04
        } else {
            0.01
        };
        return Some([1.0 - syn - mosque, mosque, 0.0]);
    }
    // US Northeast corridor (higher Jewish share).
    if in_box(lat, lon, [39.5, 43.0], [-76.0, -70.5]) {
        return Some(western_mix(0.12, year));
    }
    // North America, Western Europe, Australia, New Zealand.
    if in_box(lat, lon, [24.0, 60.0], [-135.0, -52.0])
        || in_any(
            regions,
            geo,
            &[
                "north-america",
                "france",
                "england",
                "great-britain",
                "scotland",
                "netherlands",
                "australia",
                "new-zealand",
            ],
        )
    {
        return Some(western_mix(0.07, year));
    }
    // Southern Cone (Argentina/Uruguay): noticeable Jewish community.
    if in_any(regions, geo, &["southern-cone"]) {
        return Some([0.90, 0.02, 0.01]);
    }
    None
}

/// Picks the faith of a generated place of worship at `(lat, lon)` in calendar `year`
/// using `seed`.
pub fn faith_at(lat: f64, lon: f64, year: YearCe, seed: u32) -> Faith {
    let draw = seed_unit_at(seed, STREAM_FAITH, 0);
    // Israel / Palestine: distinct mix before and after 1948.
    let [p_church, p_mosque, p_temple] = if in_box(lat, lon, [29.5, 33.4], [34.2, 35.9]) {
        if year >= YearCe(1948.0) {
            [0.15, 0.25, 0.0]
        } else {
            [0.20, 0.60, 0.0]
        }
    // Bali: predominantly Hindu temples inside Indonesia.
    } else if in_box(lat, lon, [-8.9, -8.0], [114.4, 115.8]) {
        [0.05, 0.10, 0.85]
    } else {
        let regions = Regions::shipped();
        let geo = latlon_to_geo(lat, lon);
        muslim_majority_mix(lat, lon, year, regions, geo)
            .or_else(|| asia_pacific_mix(lat, lon, year, regions, geo))
            .or_else(|| western_and_europe_mix(lat, lon, year, regions, geo))
            .unwrap_or([0.92, 0.03, 0.02])
    };
    pick(draw, p_church, p_mosque, p_temple)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn share(lat: f64, lon: f64, year: f64, faith: Faith) -> f64 {
        let n = 1_000u32;
        let hits = (0..n)
            .filter(|&i| faith_at(lat, lon, YearCe(year), i * 7919 + 13) == faith)
            .count();
        hits as f64 / f64::from(n)
    }

    #[test]
    fn regional_faith_distributions_match_history_and_geography() {
        // NYC: mostly churches, noticeable synagogues, mosques/temples in modern era.
        assert!(share(40.73, -73.96, 2026.0, Faith::Church) > 0.65);
        assert!(share(40.73, -73.96, 2026.0, Faith::Synagogue) > 0.08);
        assert!(share(40.73, -73.96, 2026.0, Faith::Mosque) > 0.03);
        assert!(share(40.73, -73.96, 2026.0, Faith::Temple) > 0.01);
        assert!(share(40.73, -73.96, 1929.0, Faith::Temple) == 0.0);

        // Istanbul & Cairo: predominantly mosques.
        assert!(share(41.01, 28.97, 2026.0, Faith::Mosque) > 0.80);
        assert!(share(30.04, 31.24, 2026.0, Faith::Mosque) > 0.80);

        // Kyoto, Delhi, Chennai & Bali: predominantly temples; Karachi: predominantly mosques.
        assert!(share(35.01, 135.76, 2026.0, Faith::Temple) > 0.80);
        assert!(share(28.61, 77.21, 2026.0, Faith::Temple) > 0.65);
        assert_eq!(share(28.61, 77.21, 1000.0, Faith::Temple), 1.0);
        assert!(share(28.61, 77.21, 1400.0, Faith::Mosque) > 0.30);
        assert_eq!(share(28.61, 77.21, 1400.0, Faith::Church), 0.0);
        assert!(share(28.61, 77.21, 1850.0, Faith::Mosque) > 0.25);
        assert!(share(13.08, 80.27, 2026.0, Faith::Temple) > 0.65);
        assert!(share(-8.50, 115.26, 2026.0, Faith::Temple) > 0.75);
        assert!(share(24.86, 67.01, 2026.0, Faith::Mosque) > 0.80);

        // Temple design respects South vs East Asia.
        assert_eq!(temple_design(35.01, 135.76), Design::TempleHall);
        assert_eq!(temple_design(28.61, 77.21), Design::Shikhara);
        assert_eq!(temple_design(13.08, 80.27), Design::Vimana);

        // Jerusalem 1929 vs 1991.
        assert!(share(31.78, 35.23, 1929.0, Faith::Mosque) > 0.50);
        assert!(share(31.78, 35.23, 1991.0, Faith::Synagogue) > 0.50);

        // Warsaw 1929 vs 1991.
        assert!(share(52.23, 21.01, 1929.0, Faith::Synagogue) > 0.08);
        assert!(share(52.23, 21.01, 1991.0, Faith::Synagogue) < 0.05);

        // London & Manila.
        assert!(share(51.51, -0.12, 2026.0, Faith::Church) > 0.70);
        assert!(share(14.60, 120.98, 2026.0, Faith::Church) > 0.80);
    }
}
