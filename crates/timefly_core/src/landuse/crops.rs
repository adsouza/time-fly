//! Which crop a farm field grows at a place and date. Where and when each crop grew is in
//! `data/ecology/crops.json` (lat/lon boxes with dates, [`crate::ranges`]); the code keeps the
//! regional mixes (how often each crop wins). Wheat stands in for the other small grains
//! (barley, millet, sorghum).

use crate::deep_time::YearsBp;
use crate::ranges::{Area, any};
use serde::Deserialize;
use std::sync::LazyLock;

/// A field crop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Crop {
    Wheat,
    Corn,
    Rice,
    Sunflower,
}

/// `data/ecology/crops.json`: the places and dates of each crop.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CropTable {
    #[serde(rename = "about")]
    _about: String,
    pub farming: Vec<Area>,
    pub americas: Vec<Area>,
    pub native_maize: Vec<Area>,
    pub colonial_maize: Vec<Area>,
    pub colonial_wheat: Vec<Area>,
    pub no_farming_yet: Vec<Area>,
    pub paddy: Vec<Area>,
    pub old_world_maize: Vec<Area>,
    pub wheat: Vec<Area>,
    pub native_sunflower: Vec<Area>,
    pub sunflower: Vec<Area>,
    pub sunflower_belt: Vec<Area>,
}

impl CropTable {
    /// Each list, named as in the file.
    pub fn lists(&self) -> [(&'static str, &[Area]); 12] {
        [
            ("farming", &self.farming),
            ("americas", &self.americas),
            ("native_maize", &self.native_maize),
            ("colonial_maize", &self.colonial_maize),
            ("colonial_wheat", &self.colonial_wheat),
            ("no_farming_yet", &self.no_farming_yet),
            ("paddy", &self.paddy),
            ("old_world_maize", &self.old_world_maize),
            ("wheat", &self.wheat),
            ("native_sunflower", &self.native_sunflower),
            ("sunflower", &self.sunflower),
            ("sunflower_belt", &self.sunflower_belt),
        ]
    }
}

/// The shipped crop table, parsed once (a compiled-in table; its test checks it).
pub static CROPS: LazyLock<CropTable> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../data/ecology/crops.json"))
        .unwrap_or_else(|e| panic!("data/ecology/crops.json: {e}"))
});

/// The seed of a field's `roll` for [`choose`], hashed with the field's key.
pub const SEED_CROP: u32 = 0xa7cc91;

/// Where in the regional mix's rolls the sunflower fields begin: past the maize, in what is
/// otherwise wheat's.
const SUNFLOWER_FROM: f32 = 0.65;
/// The share of the fields under sunflowers in the belts where they are a main crop (Ukraine,
/// southern Russia, the lower Danube, Thrace), where they are one crop among many, and in the
/// gardens of the peoples of North America before settlers came.
const SUNFLOWER_SHARES: [f32; 3] = [0.2, 0.08, 0.1];

/// The contact table speaks from this year on: every American field before it is its own
/// people's.
const CONTACT_FROM: f64 = 1500.0;

/// Whether `roll` falls among the sunflower fields at `lat`, `lon`, where `native` peoples or
/// else the farmers of the modern oil crop till them.
fn sunflowers(age: YearsBp, lat: f64, lon: f64, roll: f32, native: bool) -> bool {
    let t = &*CROPS;
    let at = |areas: &[Area]| any(areas, age, lat, lon);
    let [belt, among, gardens] = SUNFLOWER_SHARES;
    let share = match native {
        true if at(&t.native_sunflower) => gardens,
        false if at(&t.sunflower_belt) => belt,
        false if at(&t.sunflower) => among,
        _ => 0.0,
    };
    (SUNFLOWER_FROM..SUNFLOWER_FROM + share).contains(&roll)
}

/// The crop a field at `lat`, `lon` grows at `age`, with `roll` in `[0, 1)` picking within the
/// regional mix; `None` where nobody farmed yet. Stylised regional mixes on land already
/// cultivated at that age.
pub fn choose(age: YearsBp, lat: f64, lon: f64, roll: f32) -> Option<Crop> {
    use Crop::*;
    let t = &*CROPS;
    let at = |areas: &[Area]| any(areas, age, lat, lon);
    if !at(&t.farming) {
        return None;
    }
    if at(&t.americas) {
        // European wheat joins maize, and maize spreads past its old fields, only where and
        // once settlers farm.
        let settled = super::frontier::settled(lat, lon, age.date());
        let native = age.date() < CONTACT_FROM || !settled;
        if sunflowers(age, lat, lon, roll, native) {
            return Some(Sunflower);
        }
        if settled && at(&t.colonial_wheat) && roll >= 0.65 {
            return Some(Wheat);
        }
        return (at(&t.native_maize) || settled && at(&t.colonial_maize)).then_some(Corn);
    }
    if at(&t.no_farming_yet) {
        return None;
    }
    if at(&t.paddy) && (roll < 0.72 || lat.abs() < 24.) {
        return Some(Rice);
    }
    if sunflowers(age, lat, lon, roll, false) {
        return Some(Sunflower);
    }
    if at(&t.old_world_maize) && roll < 0.3 {
        return Some(Corn);
    }
    at(&t.wheat).then_some(Wheat)
}

#[cfg(test)]
mod tests {
    use super::Crop::*;
    use super::*;

    #[test]
    fn the_crop_table_is_well_formed() {
        for (name, areas) in CROPS.lists() {
            assert!(!areas.is_empty(), "{name} is empty");
            crate::ranges::check_all(name, areas).unwrap();
        }
    }

    #[test]
    fn regional_crops_follow_the_snapshot() {
        assert_eq!(choose(YearsBp(1000.), 35., -90., 0.9), Some(Corn));
        assert_eq!(choose(YearsBp(1000.), 48., 3., 0.1), Some(Wheat));
        assert_eq!(choose(YearsBp(0.), 24., 101., 0.3), Some(Rice));
        assert_eq!(choose(YearsBp(15000.), 35., -90., 0.1), None);
    }

    #[test]
    fn sunflowers_follow_their_spread() {
        let share = |age: YearsBp, lat, lon| {
            let rolls = 1_000;
            let grown = (0..rolls)
                .filter(|k| {
                    choose(age, lat, lon, (*k as f32 + 0.5) / rolls as f32) == Some(Sunflower)
                })
                .count();
            grown as f32 / rolls as f32
        };
        let year = YearsBp::of_year;
        // Ukraine's steppe, a main crop from the nineteenth century on; none before.
        assert_eq!(share(year(1776), 48., 34.), 0.);
        assert!((share(YearsBp(0.), 48., 34.) - 0.2).abs() < 0.01);
        assert!((share(year(1929), 48., 34.) - 0.2).abs() < 0.01);
        // South-western France and Tuscany, La Mancha, the Dakotas: late, and one crop of many.
        for (lat, lon) in [(43.8, 1.), (43.3, 11.3), (39.5, -3.), (47., -99.)] {
            assert_eq!(share(year(1929), lat, lon), 0., "({lat}, {lon})");
            let now = share(YearsBp(0.), lat, lon);
            assert!((now - 0.08).abs() < 0.01, "({lat}, {lon}): {now}");
        }
        // The Tennessee valley's first gardens grew them before maize came, and beside it.
        assert_eq!(share(YearsBp(5_500.), 35.5, -87.), 0.);
        assert!((share(YearsBp(3_000.), 35.5, -87.) - 0.1).abs() < 0.01);
        assert!((share(YearsBp(500.), 35.5, -87.) - 0.1).abs() < 0.01);
        assert_eq!(share(year(1929), 35.5, -87.), 0.);
        // Never in England's fields, nor a paddy.
        assert_eq!(share(YearsBp(0.), 52., -1.), 0.);
        assert_eq!(share(YearsBp(0.), 24., 101.), 0.);
    }

    #[test]
    fn maize_and_rice_follow_their_spread() {
        let all = |age, lat, lon| [0.1, 0.5, 0.9].map(|r| choose(YearsBp(age), lat, lon, r));
        // The 1526 stop, before colonial wheat: Tenochtitlan, Cahokia, Cusco.
        for (lat, lon) in [(19.4, -99.1), (38.6, -90.1), (-13.5, -72.)] {
            assert_eq!(all(500., lat, lon), [Some(Corn); 3], "({lat}, {lon})");
        }
        // Mexico at 9 ka, but not yet the Ohio valley or the Andes.
        assert_eq!(choose(YearsBp(9000.), 19.4, -99.1, 0.5), Some(Corn));
        assert_eq!(choose(YearsBp(5000.), 40., -83., 0.5), None);
        assert_eq!(choose(YearsBp(8000.), -13.5, -72., 0.5), None);
        assert_eq!(choose(YearsBp(1000.), 40., -83., 0.5), Some(Corn));
        // Colonial wheat after 1550 in temperate America.
        assert_eq!(choose(YearsBp(97.), 40., -95., 0.9), Some(Wheat));
        // The Ohio valley is maize alone until its settlers come (1790), Virginia until 1607,
        // and California has no fields until 1769.
        let in_year = |year, lat, lon| all(YearsBp::of_year(year).0, lat, lon);
        for year in [1600, 1655, 1728, 1776] {
            assert_eq!(in_year(year, 40., -83.), [Some(Corn); 3], "{year}");
            assert_eq!(
                in_year(year, 37.5, -77.3).contains(&Some(Wheat)),
                year > 1607,
                "{year}"
            );
            assert_eq!(
                in_year(year, 36.7, -119.8)[0].is_some(),
                year > 1769,
                "{year}"
            );
        }
        assert!(in_year(1857, 40., -83.).contains(&Some(Wheat)));
        // Harappan, Yellow River and Jomon fields are not paddies.
        for (age, lat, lon) in [
            (4500., 23.9, 70.2),
            (4500., 30.6, 72.9),
            (6000., 34.8, 111.2),
            (5000., 35.7, 139.7),
        ] {
            assert!(!all(age, lat, lon).contains(&Some(Rice)), "({lat}, {lon})");
        }
        // The Yangtze at 8 ka, the Ganges at 3 ka and Japan at 1 ka are.
        for (age, lat, lon) in [
            (8000., 30.5, 114.3),
            (3000., 25.6, 85.1),
            (1000., 35., 135.8),
        ] {
            assert_eq!(
                choose(YearsBp(age), lat, lon, 0.1),
                Some(Rice),
                "({lat}, {lon})"
            );
        }
    }
}
