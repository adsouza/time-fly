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
/// The bath house of 1987 (m from the site's middle).
const OLD_BATHS: Vec2 = Vec2::new(-108., -50.);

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
    serde_json::from_str(timefly_core::packed::text(
        "landmarks/sites/blue-lagoon.json",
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
    if s.full() {
        match (id, today) {
            // Off the bath house beside the plant, and in the spa's own lagoon.
            ("svartsengi", false) => land.bathers(s, OLD_BATHS, 70., None, 14.),
            ("blue-lagoon", true) => land.bathers(s, Vec2::ZERO, 370., Some(b'b'), 48.),
            _ => {}
        }
    }
    Some(())
}

#[cfg(test)]
mod checks;
