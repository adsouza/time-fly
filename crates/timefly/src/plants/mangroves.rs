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

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::math::DVec3;
    use timefly_core::region::biome::{BiomeClass, VegetationEra};
    use timefly_core::vegetation::place::Plant;

    use super::*;
    use crate::plants::tiles::TileKey;

    fn plant(kind: PlantKind, x: f64) -> Plant {
        Plant {
            kind,
            local_m: DVec3::new(x, 1.0, 0.0),
            height_m: 6.0,
            yaw: 0.0,
            seed: 1,
            biome: BiomeClass::TropicalRainforest,
            era: VegetationEra::FloweringPlants,
        }
    }

    /// The trees a tile's sights stand at (x, m), if it has any.
    fn sights(world: &World, tile: Entity) -> Option<Vec<f64>> {
        let sights = world.get::<Sights>(tile)?;
        Some(sights.0.iter().map(|s| s.at_m.x).collect())
    }

    #[test]
    fn a_shown_tile_of_mangroves_is_told_once_by_every_eighth_tree() {
        let mut world = World::new();
        let mut tiles = PlantTiles::default();
        let mut wood = |ix, class, kind, shown| {
            let tile = world.spawn_empty().id();
            // Palms between the trees count for nothing.
            let plants: Vec<Plant> = (0..20)
                .flat_map(|x| [plant(kind, f64::from(x)), plant(PlantKind::Palm, 0.5)])
                .collect();
            tiles.put(TileKey { class, ix, iz: 0 }, tile, &plants, shown);
            tile
        };
        let mangroves = wood(0, SizeClass::Tree, PlantKind::Mangrove, true);
        let hidden = wood(1, SizeClass::Tree, PlantKind::Mangrove, false);
        let palms = wood(2, SizeClass::Tree, PlantKind::Palm, true);
        let low = wood(3, SizeClass::Shrub, PlantKind::Mangrove, true);
        world.insert_resource(tiles);
        world.run_system_once(mark).unwrap();
        assert_eq!(sights(&world, mangroves), Some(vec![0.0, 8.0, 16.0]));
        let first = &world.get::<Sights>(mangroves).unwrap().0[0];
        assert_eq!(first.find, Find::phenomenon(Phenomenon::Mangroves));
        for tile in [hidden, palms, low] {
            assert_eq!(sights(&world, tile), None);
        }
        // Looked through once: what the tally has taken is not told again.
        world.entity_mut(mangroves).remove::<Sights>();
        world.run_system_once(mark).unwrap();
        assert_eq!(sights(&world, mangroves), None);
    }
}
