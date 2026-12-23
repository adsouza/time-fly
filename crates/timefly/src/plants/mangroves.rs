//! Tells the tally where the mangrove forests stand ([`crate::spotting`]).
use super::PlantTiles;
use crate::scene::PlantTileSystems;
use crate::spotting::{Sight, Sights};
use bevy::prelude::*;
use timefly_core::discoveries::{Find, kinds::Phenomenon};
use timefly_core::vegetation::kinds::{PlantKind, SizeClass};

/// One mangrove in this many stands for its neighbours.
const EVERY: usize = 8;

pub(super) fn install(app: &mut App) {
    app.add_systems(PostUpdate, mark.after(PlantTileSystems));
}

/// A tile already looked through.
#[derive(Component)]
struct Checked;

fn mark(mut commands: Commands, tiles: Res<PlantTiles>, checked: Query<(), With<Checked>>) {
    for tile in tiles.placed() {
        if !tile.shown || tile.key.class != SizeClass::Tree || checked.contains(tile.entity) {
            continue;
        }
        let mangroves = tile.plants.iter().filter(|p| p.kind == PlantKind::Mangrove);
        let sights: Vec<Sight> = mangroves
            .step_by(EVERY)
            .map(|p| Sight {
                find: Find::phenomenon(Phenomenon::Mangroves),
                at_m: p.local_m,
                size_m: p.height_m,
            })
            .collect();
        let mut tile = commands.entity(tile.entity);
        tile.insert(Checked);
        if !sights.is_empty() {
            tile.insert(Sights(sights));
        }
    }
}
