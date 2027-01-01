//! Where tower karst stands today: the few humid limestone lands whose rock rises in towers,
//! cones and mogotes (fenglin, fengcong, cockpits), as rough latitude and longitude boxes.
//!
//! The region grid records no lithology, so in deep time karst towers stand in a planet-fixed
//! noise province ([`super::place::carbonate_province`], builder's call C7). While the map is
//! today's geography ([`PRESENT_GEOGRAPHY_YEARS`]), a noise province drops towers where there is
//! no tower karst at all (a cone stood in 1526 Manhattan's oak forest), so at those ages a tower
//! stands only inside one of [`AREAS`].
//!
//! Sources: Ford & Williams, *Karst Hydrogeology and Geomorphology* (2007), ch. 9 (tower and
//! cone karst); UNESCO World Heritage listings South China Karst (2007, 2014), Ha Long Bay
//! (1994), Trang An (2014), Phong Nha-Ke Bang (2003), Gunung Mulu (2000), Puerto-Princesa
//! Subterranean River (1999), Viñales Valley (1999). The boxes are drawn round each district by
//! hand, a few tens of kilometres generous.

/// The ages (years BP) at which the region maps present-day geography (ICE-6G frames reach
/// 26 ka; this stops at the last glacial maximum, as the recent fauna does).
pub const PRESENT_GEOGRAPHY_YEARS: f64 = crate::deep_time::LAST_GLACIAL_MAXIMUM.0;

/// Inside an area the province's noise still thins the towers, but never below this strength.
pub const AREA_FLOOR: f32 = 0.6;

/// A tower-karst district: its name and box (south, north latitude; west, east longitude, in
/// degrees).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub name: &'static str,
    pub lat: [f64; 2],
    pub lon: [f64; 2],
}

const fn area(name: &'static str, lat: [f64; 2], lon: [f64; 2]) -> Area {
    Area { name, lat, lon }
}

/// The tower-karst districts, west to east.
pub const AREAS: [Area; 18] = [
    area("cuba-vinales", [22.3, 23.0], [-84.3, -83.3]),
    area("jamaica-cockpit-country", [18.15, 18.5], [-77.95, -77.35]),
    area("puerto-rico-karst-belt", [18.25, 18.5], [-67.25, -66.1]),
    area("myanmar-hpa-an", [16.6, 17.1], [97.4, 97.9]),
    area("thailand-phang-nga-krabi", [7.5, 9.3], [98.2, 99.3]),
    area("malaysia-perlis-langkawi", [6.1, 6.75], [99.6, 100.45]),
    area("malaysia-kinta-ipoh", [4.3, 4.9], [100.9, 101.35]),
    area("laos-vang-vieng", [18.6, 19.3], [102.1, 102.8]),
    area("south-china-karst", [22.0, 26.5], [103.0, 111.5]),
    area("laos-khammouane-phong-nha", [16.9, 18.3], [104.3, 106.6]),
    area("northern-vietnam", [20.0, 23.4], [104.8, 108.0]),
    area("java-gunung-sewu", [-8.25, -7.9], [110.2, 111.2]),
    area("borneo-sangkulirang", [0.4, 1.6], [116.9, 118.5]),
    area("borneo-mulu", [3.8, 4.4], [114.6, 115.1]),
    area("palawan", [9.9, 12.4], [118.6, 120.5]),
    area("sulawesi-maros-pangkep", [-5.2, -4.6], [119.4, 120.0]),
    area("bohol-chocolate-hills", [9.65, 10.0], [123.95, 124.35]),
    area("raja-ampat", [-2.4, 0.3], [129.7, 131.1]),
];

use crate::region::bedrock::{self, BedrockCell, Lithology};

/// Maximum absolute latitude (degrees) where Macrostrat carbonate polygons extend tower karst
/// beyond the curated districts in [`AREAS`].
pub const TROPICAL_KARST_MAX_LAT_DEG: f64 = 27.0;

/// Minimum tower-karst province strength on extended tropical Macrostrat carbonate cells (lower
/// than [`AREA_FLOOR`] so curated tower-karst districts remain fullest).
pub const MACROSTRAT_CARBONATE_FLOOR: f32 = 0.25;

/// Why today's geography permits tower karst at a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TowerKarstSite {
    /// Inside one of the curated humid tower-karst districts in [`AREAS`].
    Curated,
    /// On a Macrostrat carbonate polygon within [`TROPICAL_KARST_MAX_LAT_DEG`].
    MacrostratCarbonate,
}

/// The tower-karst district at `lat`, `lon` (degrees), if any.
pub fn area_at(lat: f64, lon: f64) -> Option<&'static Area> {
    AREAS
        .iter()
        .find(|a| (a.lat[0]..=a.lat[1]).contains(&lat) && (a.lon[0]..=a.lon[1]).contains(&lon))
}

/// Whether today's geography permits tower karst at `(lat, lon)`, preserving all curated
/// districts in [`AREAS`] (since SE Asia relies on generalized 1:35M Macrostrat geology) and
/// extending tower karst to additional tropical/subtropical Macrostrat carbonate belts.
pub fn tower_karst_site(lat: f64, lon: f64) -> Option<TowerKarstSite> {
    if area_at(lat, lon).is_some() {
        return Some(TowerKarstSite::Curated);
    }
    if lat.abs() <= TROPICAL_KARST_MAX_LAT_DEG
        && bedrock::at(lat, lon).is_some_and(BedrockCell::is_carbonate)
    {
        return Some(TowerKarstSite::MacrostratCarbonate);
    }
    None
}

/// Whether `(lat, lon)` lies on carbonate bedrock (either a curated karst district or Macrostrat).
pub fn is_carbonate(lat: f64, lon: f64) -> bool {
    area_at(lat, lon).is_some() || bedrock::at(lat, lon).is_some_and(BedrockCell::is_carbonate)
}

/// Lithology-grounded `(min_slope, prob_multiplier)` for overhangs (`overhang = true`) and ledges
/// (`overhang = false`) at `(lat, lon)`. Missing bedrock cells return neutral `(default, 1.0)`.
pub fn slope_rock_bias(lat: f64, lon: f64, overhang: bool, default_min_slope: f32) -> (f32, f64) {
    let Some(cell) = bedrock::at(lat, lon) else {
        return (default_min_slope, 1.0);
    };
    if cell.is_carbonate() {
        return if overhang { (0.45, 1.35) } else { (0.30, 1.20) };
    }
    match cell.lithology() {
        Lithology::Sandstone
        | Lithology::Shale
        | Lithology::Sedimentary
        | Lithology::Evaporite
        | Lithology::MaficVolcanic
        | Lithology::FelsicVolcanic
        | Lithology::Volcanic => {
            if overhang {
                (default_min_slope, 1.0)
            } else {
                (0.32, 1.15)
            }
        }
        Lithology::Granitic
        | Lithology::MaficPlutonic
        | Lithology::Gneiss
        | Lithology::Metamorphic => {
            if overhang {
                (0.62, 0.70)
            } else {
                (0.42, 0.75)
            }
        }
        Lithology::Unconsolidated => (0.75, 0.15),
        Lithology::Carbonate => unreachable!("handled by cell.is_carbonate()"),
        Lithology::SchistSlate | Lithology::QuartziteMarble | Lithology::None => {
            (default_min_slope, 1.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tower_karst_stands_in_guilin_and_ha_long_and_not_in_manhattan() {
        assert_eq!(
            area_at(24.78, 110.49).map(|a| a.name),
            Some("south-china-karst")
        );
        assert_eq!(
            area_at(20.91, 107.18).map(|a| a.name),
            Some("northern-vietnam")
        );
        assert_eq!(area_at(22.62, -83.71).map(|a| a.name), Some("cuba-vinales"));
        assert_eq!(
            tower_karst_site(20.91, 107.18),
            Some(TowerKarstSite::Curated)
        );
        for (lat, lon) in [(40.737, -74.009), (43.0, 5.0), (51.5, -0.12), (-3.4, -60.0)] {
            assert_eq!(area_at(lat, lon), None, "{lat}, {lon}");
            assert_eq!(tower_karst_site(lat, lon), None, "{lat}, {lon}");
        }
    }

    #[test]
    fn macrostrat_grounds_temperate_overhangs_and_neutral_ocean() {
        assert!(is_carbonate(46.54, 11.83), "Dolomites carbonate");
        assert!(is_carbonate(43.78, 6.36), "Verdon carbonate");
        assert_eq!(
            tower_karst_site(46.54, 11.83),
            None,
            "Dolomites outside tropics"
        );
        assert_eq!(
            tower_karst_site(43.78, 6.36),
            None,
            "Verdon outside tropics"
        );

        let (carb_min, carb_mul) = slope_rock_bias(43.78, 6.36, true, 0.55);
        let (gran_min, gran_mul) = slope_rock_bias(37.74, -119.53, true, 0.55);
        assert!(carb_min < 0.55 && carb_mul > 1.0, "{carb_min} {carb_mul}");
        assert!(gran_min > 0.55 && gran_mul < 1.0, "{gran_min} {gran_mul}");

        // Open Mediterranean Sea has no bedrock -> neutral bias.
        assert_eq!(slope_rock_bias(43.0, 5.0, true, 0.55), (0.55, 1.0));
        assert_eq!(slope_rock_bias(43.0, 5.0, false, 0.35), (0.35, 1.0));
    }

    #[test]
    fn every_area_is_a_box_south_to_north_and_west_to_east() {
        for a in &AREAS {
            assert!(a.lat[0] < a.lat[1] && a.lon[0] < a.lon[1], "{}", a.name);
            assert!(
                a.lat[1] - a.lat[0] <= 5.0 && a.lon[1] - a.lon[0] <= 9.0,
                "{}",
                a.name
            );
        }
    }
}
