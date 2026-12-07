//! The plant range tables: `data/ecology/crops.json` for farm fields and
//! `data/ecology/plants.json` for coconut palms, fruit trees and the Venus
//! flytrap. The code keeps the regional mixes (how often each crop wins); the
//! tables keep the places and dates.
use serde::Deserialize;
use std::sync::LazyLock;
use timefly_core::ranges::Area;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Crops {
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
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plants {
    #[serde(rename = "about")]
    _about: String,
    pub coconut: Vec<Area>,
    pub pineapple: Vec<Area>,
    pub venus_flytrap: Vec<Area>,
    pub banana: Vec<Area>,
}

#[cfg(test)]
impl Crops {
    fn lists(&self) -> [(&'static str, &[Area]); 9] {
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
        ]
    }
}

#[cfg(test)]
impl Plants {
    fn lists(&self) -> [(&'static str, &[Area]); 4] {
        [
            ("coconut", &self.coconut),
            ("pineapple", &self.pineapple),
            ("venus_flytrap", &self.venus_flytrap),
            ("banana", &self.banana),
        ]
    }
}

pub(super) static CROPS: LazyLock<Crops> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../data/ecology/crops.json"))
        .unwrap_or_else(|e| panic!("data/ecology/crops.json: {e}"))
});

pub(super) static PLANTS: LazyLock<Plants> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../data/ecology/plants.json"))
        .unwrap_or_else(|e| panic!("data/ecology/plants.json: {e}"))
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plant_tables_are_well_formed() {
        for (name, areas) in CROPS.lists().into_iter().chain(PLANTS.lists()) {
            assert!(!areas.is_empty(), "{name} is empty");
            timefly_core::ranges::check_all(name, areas).unwrap();
        }
    }
}
