//! The plant range table in `data/ecology/plants.json`: where and when each
//! crop, fruit tree, coconut palm and the Venus flytrap grows. The code keeps
//! the regional mixes (how often each crop wins); the table keeps the places
//! and dates.
use serde::Deserialize;
use std::sync::LazyLock;
use timefly_core::ranges::Area;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Tables {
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
    pub coconut: Vec<Area>,
    pub pineapple: Vec<Area>,
    pub venus_flytrap: Vec<Area>,
    pub banana: Vec<Area>,
}

#[cfg(test)]
impl Tables {
    fn lists(&self) -> [(&'static str, &[Area]); 13] {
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
            ("coconut", &self.coconut),
            ("pineapple", &self.pineapple),
            ("venus_flytrap", &self.venus_flytrap),
            ("banana", &self.banana),
        ]
    }
}

pub(super) static RANGES: LazyLock<Tables> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../data/ecology/plants.json"))
        .unwrap_or_else(|e| panic!("data/ecology/plants.json: {e}"))
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plant_tables_are_well_formed() {
        for (name, areas) in RANGES.lists() {
            assert!(!areas.is_empty(), "{name} is empty");
            timefly_core::ranges::check_all(name, areas).unwrap();
        }
    }
}
