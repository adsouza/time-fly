//! The Blue Lagoon and the Svartsengi power plant whose spent brine fills it: four adjoining
//! sites cut from one survey (`data/landmarks/sites/blue-lagoon.json`, from
//! `tools/bakers/bake_blue_lagoon.py`). A stage's phase names its ground: `1987` has the old
//! bathing lagoon beside the plant and white silica flats, `today` the spa in the western lava,
//! inside the barrier that turned the lava of 2023 to 2025.
mod ground;
mod works;

use super::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// The phase drawn as the place is now; the other is the 1980s'.
const TODAY: &str = "today";

#[derive(Deserialize)]
struct Survey {
    sites: BTreeMap<String, Tract>,
}
#[derive(Deserialize)]
struct Tract {
    size: [f32; 2],
    ground: BTreeMap<String, ground::Grid>,
    buildings: Vec<works::Building>,
    paths: Vec<works::Walk>,
    pipes: Vec<Vec<[f32; 2]>>,
}

static SURVEY: LazyLock<Survey> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../../data/landmarks/sites/blue-lagoon.json"
    ))
    .expect("the lagoon's survey parses")
});

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    let tract = SURVEY.sites.get(id)?;
    let phase = s.phase?;
    let land = ground::Land::new(tract.ground.get(phase)?, tract.size);
    land.draw(s);
    let today = phase == TODAY;
    for b in tract.buildings.iter().filter(|b| b.stands(today)) {
        b.raise(s, &land);
    }
    works::pipes(s, &land, &tract.pipes);
    if today {
        works::walks(s, &land, &tract.paths);
        if id == "svartsengi" {
            works::flues(s, &land);
        }
    } else if id == "svartsengi" {
        works::bath_house(s, &land);
    }
    Some(())
}

#[cfg(test)]
mod checks;
