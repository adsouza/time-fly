//! The continent a point's crust belongs to (M4 design §5.2, "Continents"; plan Task 3): cacti
//! grow only in the Americas, spurges in Africa and Asia, eucalypts in Australia.
//!
//! The rule is a handful of boxes over present-day latitude and longitude
//! ([`continent_of_present`]), applied to the crust's present-day position: a texel keyed to a
//! tracked plate ([`LatticeKey::Tracked`]) is placed by its plate-fixed direction, which is where
//! that crust lies today, so a Cretaceous Sahara is still Africa. Recent eras' texels are
//! [`LatticeKey::Geographic`], already present-day; crust with no valid plate
//! ([`LatticeKey::EraFixed`]) is [`Continent::Unknown`]. The boxes are coarse: near a boundary a
//! plate's edge lands on whichever box holds it today, and drifted crust far from its continent
//! (a Pangaean interior at 250 Ma) still takes its present-day box.

use crate::geo::{RenderDir, geo_to_latlon, render_to_geo};
use crate::region::coarse::LatticeKey;

/// A continent, as the ecology field's byte 1 stores it (`Continent as u8`, in its low nibble).
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Deserialize)]
pub enum Continent {
    Unknown,
    Americas,
    Africa,
    Eurasia,
    Australia,
    Antarctica,
}

impl Continent {
    /// Every continent, in discriminant order (`ALL[i] as usize == i`).
    pub const ALL: [Continent; 6] = [
        Continent::Unknown,
        Continent::Americas,
        Continent::Africa,
        Continent::Eurasia,
        Continent::Australia,
        Continent::Antarctica,
    ];

    /// The continent an ecology byte 1 holds (`None` past the last).
    pub fn from_u8(code: u8) -> Option<Continent> {
        Continent::ALL.get(usize::from(code)).copied()
    }

    /// The continent an ecology byte 1 holds in its low nibble (the high one is the mangrove
    /// level, [`ecology_mangrove`](crate::region::grid::ecology_mangrove)).
    pub fn of_ecology(byte: u8) -> Option<Continent> {
        Continent::from_u8(crate::region::grid::ecology_continent(byte))
    }
}

/// The continent at a present-day latitude and longitude (degrees, longitude in −180..=180).
/// Boxes, the first that holds the point wins:
/// 1. Antarctica: latitude below −60;
/// 2. the Americas: longitude in [−170, −30];
/// 3. Australia: latitude in [−50, −10] and longitude in [110, 180];
/// 4. Eurasia (Arabia): latitude above 12 and longitude in [35, 60];
/// 5. Africa: longitude in [−20, 52] and latitude in [−36, 37];
/// 6. Eurasia: everything else.
pub fn continent_of_present(lat_deg: f64, lon_deg: f64) -> Continent {
    let (lat, lon) = (lat_deg, lon_deg);
    if lat < -60.0 {
        Continent::Antarctica
    } else if (-170.0..=-30.0).contains(&lon) {
        Continent::Americas
    } else if (-50.0..=-10.0).contains(&lat) && (110.0..=180.0).contains(&lon) {
        Continent::Australia
    } else if lat > 12.0 && (35.0..=60.0).contains(&lon) {
        Continent::Eurasia
    } else if (-20.0..=52.0).contains(&lon) && (-36.0..=37.0).contains(&lat) {
        Continent::Africa
    } else {
        Continent::Eurasia
    }
}

/// The height (m) from which Africa's mountains south of the Sahara grow conifers: the
/// Afromontane forests' African pencil cedar (*Juniperus procera*, Ethiopia to Malawi, about
/// 1,500–3,000 m) and Mulanje cedar (*Widdringtonia*), with the yellowwoods (*Podocarpus*).
pub const AFROMONTANE_CONIFER_FROM_M: f64 = 1_500.0;

/// The southern edge (latitude) of North Africa's conifers: the Atlas cedar, Aleppo pine and
/// junipers of the Maghreb lie north of it, the Sahara's few trees between.
pub const SAHARA_CONIFER_EDGE_LAT: f64 = 20.0;

/// Whether conifers (`PlantKind::ConiferTree`, the fir-and-pine look) grow wild at a present-day
/// latitude and longitude (degrees), at `height_m` above the sea. No pine, fir or spruce is
/// native south of the Sahara, nor any conifer of that look on Madagascar or the islands round
/// it: the conifers there (pines and cypresses on Madagascar's highlands, pines in South Africa
/// and Eswatini) were planted from the colonial era on. So:
///
/// 1. the western Indian Ocean's islands (Madagascar, the Comoros, the Mascarenes, the
///    Seychelles: latitude in [−27, −3], longitude in [43, 64]) grow none;
/// 2. Africa south of [`SAHARA_CONIFER_EDGE_LAT`] grows them only on its mountains, from
///    [`AFROMONTANE_CONIFER_FROM_M`] up;
/// 3. everywhere else, as the climate's tables say.
pub fn conifers_native(lat_deg: f64, lon_deg: f64, height_m: f64) -> bool {
    let (lat, lon) = (lat_deg, lon_deg);
    if (-27.0..=-3.0).contains(&lat) && (43.0..=64.0).contains(&lon) {
        false
    } else if continent_of_present(lat, lon) == Continent::Africa && lat < SAHARA_CONIFER_EDGE_LAT {
        height_m >= AFROMONTANE_CONIFER_FROM_M
    } else {
        true
    }
}

/// Whether fly agarics (*Amanita muscaria*) grow wild at a present-day latitude and longitude
/// (degrees): under the birches, pines and spruces of the north, in the Americas down to
/// Colombia's Andes, elsewhere to the subtropics. In the south they came with planted pines in
/// the last two centuries, to plantations and parks the vegetation doesn't tell from wild woods.
pub fn fly_agaric_native(lat_deg: f64, lon_deg: f64) -> bool {
    let south = if continent_of_present(lat_deg, lon_deg) == Continent::Americas {
        4.0
    } else {
        20.0
    };
    lat_deg >= south
}

/// The longitude (°E) east of which the Australian box holds islands of the Pacific: New
/// Zealand, New Caledonia, Vanuatu and Fiji, whose floras never had Australia's eucalypts.
pub const PACIFIC_ISLANDS_FROM_LON: f64 = 160.0;

/// The continent whose plants grow today at `dir`, on `continent`'s box: Australia's own but for
/// the Pacific islands in it, which take the plain mix of their climate.
pub fn flora(continent: Continent, dir: RenderDir) -> Continent {
    let pacific = || geo_to_latlon(render_to_geo(dir)).1 >= PACIFIC_ISLANDS_FROM_LON;
    if continent == Continent::Australia && pacific() {
        Continent::Unknown
    } else {
        continent
    }
}

/// The continent of a texel's crust, from its lattice key (module docs).
pub fn continent_of_key(key: &LatticeKey) -> Continent {
    let present = match *key {
        LatticeKey::Geographic(d) => d,
        LatticeKey::Tracked { plate_fixed, .. } => plate_fixed,
        LatticeKey::EraFixed(_) => return Continent::Unknown,
    };
    let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(present)));
    continent_of_present(lat, lon)
}

/// Plate-aware continent at the same texel used to place the anchor plant.
pub fn at_plant(grid: &crate::region::grid::RegionGrid, p: &super::place::Plant) -> Continent {
    let (field, i) = crate::spatial::pick_texel(grid, p.local_m.x, p.local_m.z, p.seed);
    Continent::of_ecology(field.ecology()[i][crate::region::grid::ECOLOGY_CONTINENT])
        .unwrap_or(Continent::Unknown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::geodynamics::PlateId;

    #[test]
    fn continents_of_known_places() {
        for (place, lat, lon, want) in [
            ("Tucson", 32.2, -110.9, Continent::Americas),
            ("the Sahara", 23.0, 12.0, Continent::Africa),
            ("the Gobi", 43.0, 105.0, Continent::Eurasia),
            ("Alice Springs", -23.7, 133.9, Continent::Australia),
            ("Riyadh", 24.7, 46.7, Continent::Eurasia),
            ("Vostok", -78.5, 106.8, Continent::Antarctica),
        ] {
            assert_eq!(continent_of_present(lat, lon), want, "{place}");
        }
    }

    /// The boxes' edges and their order: each box's corner points, and the ones just outside.
    #[test]
    fn the_boxes_apply_in_order() {
        use Continent::*;
        for (lat, lon, want) in [
            (-60.5, -70.0, Antarctica), // below −60 wins over the Americas
            (-59.5, -70.0, Americas),
            (10.0, -170.0, Americas),
            (10.0, -170.5, Eurasia), // the Bering side of the Pacific
            (10.0, -30.0, Americas),
            (10.0, -29.5, Eurasia), // the mid-Atlantic, west of Africa's box
            (-10.0, 110.0, Australia),
            (-9.5, 120.0, Eurasia), // Indonesia
            (-50.0, 180.0, Australia),
            (12.5, 40.0, Eurasia), // Arabia wins over Africa's box
            (11.5, 40.0, Africa),  // the Horn of Africa
            (37.0, -20.0, Africa),
            (37.5, 10.0, Eurasia), // Sicily
            (-36.0, 52.0, Africa),
            (-36.5, 20.0, Eurasia),
        ] {
            assert_eq!(continent_of_present(lat, lon), want, "({lat}, {lon})");
        }
    }

    /// Conifers grow wild in the north and on Africa's high mountains, not on Africa's lowlands
    /// south of the Sahara nor on Madagascar (the 2026-12-16 bug shot, 21.1° S 46.6° E, 1,253 m)
    /// at any height.
    #[test]
    fn conifers_grow_where_they_are_native() {
        for (place, lat, lon, height, want) in [
            ("the shot's grassland", -21.112, 46.609, 1_253.0, false),
            ("Andringitra", -22.2, 46.9, 2_000.0, false),
            ("the Comoros", -11.7, 43.3, 600.0, false),
            ("Réunion", -21.1, 55.5, 1_600.0, false),
            ("the Seychelles", -4.6, 55.5, 300.0, false),
            ("the Kalahari", -23.0, 22.0, 1_000.0, false),
            ("the Sahel", 14.0, 2.0, 250.0, false),
            ("the Serengeti", -2.3, 34.8, 1_450.0, false),
            ("Ethiopia's highlands", 9.0, 38.7, 2_400.0, true),
            ("Mount Mulanje", -15.9, 35.6, 1_900.0, true),
            ("the Atlas", 33.0, -5.0, 1_800.0, true),
            ("the Tell's Aleppo pines", 35.5, 1.0, 600.0, true),
            ("Yemen's junipers", 15.0, 44.0, 2_300.0, true),
            ("the Alps", 46.5, 10.0, 1_200.0, true),
            ("Tasmania", -42.0, 146.0, 300.0, true),
            ("Somalia's coast", -0.4, 42.5, 10.0, false),
        ] {
            assert_eq!(conifers_native(lat, lon, height), want, "{place}");
        }
    }

    /// A tracked key is placed by its plate-fixed (present-day) direction, not where the crust
    /// stood in the era; a geographic key by its own; an era-fixed key nowhere.
    #[test]
    fn keys_place_the_crust_where_it_is_today() {
        let at = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon)).0;
        assert_eq!(
            continent_of_key(&LatticeKey::Geographic(at(32.2, -110.9))),
            Continent::Americas
        );
        assert_eq!(
            continent_of_key(&LatticeKey::Tracked {
                plate_id: PlateId(701),
                plate_fixed: at(23.0, 12.0),
            }),
            Continent::Africa
        );
        assert_eq!(
            continent_of_key(&LatticeKey::EraFixed(at(23.0, 12.0))),
            Continent::Unknown
        );
        for c in Continent::ALL {
            assert_eq!(Continent::from_u8(c as u8), Some(c));
        }
        assert_eq!(Continent::from_u8(6), None);
    }

    /// Eucalypts are Australia's and Tasmania's, not New Zealand's, New Caledonia's or Fiji's,
    /// which the same box holds.
    #[test]
    fn the_pacific_islands_keep_australias_plants_out() {
        let at = |lat, lon| {
            let dir = crate::geo::geo_to_render(crate::geo::latlon_to_geo(lat, lon));
            flora(continent_of_present(lat, lon), dir)
        };
        for (place, lat, lon) in [("Yarra Ranges", -37.7, 145.7), ("Hobart", -42.9, 147.3)] {
            assert_eq!(at(lat, lon), Continent::Australia, "{place}");
        }
        for (place, lat, lon) in [
            ("Central Otago", -45.0, 169.4),
            ("Nouméa", -22.3, 166.4),
            ("Nadi", -17.8, 177.4),
        ] {
            assert_eq!(at(lat, lon), Continent::Unknown, "{place}");
        }
        assert_eq!(at(48.9, 2.35), Continent::Eurasia);
    }

    #[test]
    fn fly_agarics_are_the_norths() {
        for (lat, lon) in [(61.0, 25.0), (45.0, -72.0), (5.5, -73.5), (36.0, 138.0)] {
            assert!(fly_agaric_native(lat, lon), "{lat} {lon}");
        }
        for (lat, lon) in [(-41.0, -72.0), (-37.0, 146.0), (-42.0, 172.0), (0.0, 37.0)] {
            assert!(!fly_agaric_native(lat, lon), "{lat} {lon}");
        }
    }
}
