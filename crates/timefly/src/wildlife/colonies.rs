//! Penguin colonies in the region: where each charted colony's penguins gather
//! ([`timefly_core::fauna::colonies`]) and the large group the survey always puts there. Their
//! dots from altitude are [`super::marks`].

use super::*;
use timefly_core::fauna::colonies::colony_spots;
use timefly_core::fauna::modern::Animal;
use timefly_core::region::grid::RegionGrid;

/// The colonies' spots in the current region (region-local m), worked out once per region.
#[derive(Resource, Default)]
pub(crate) struct Colonies {
    grid: Option<std::sync::Weak<RegionGrid>>,
    pub spots: Vec<DVec3>,
}

impl Colonies {
    /// The spot of a colony inside the square `half` metres either side of `centre`, if any.
    pub fn in_tile(&self, centre: DVec2, half: f64) -> Option<DVec3> {
        self.spots
            .iter()
            .copied()
            .find(|s| (s.xz() - centre).abs().max_element() <= half)
    }
}

/// A colony's din, heard while the camera is near its spot ([`crate::audio::SoundLoop`]).
#[derive(Component)]
pub(super) struct Din;

/// Finds the region's colony spots when the region changes, and places a din at each.
pub(super) fn update(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    mut colonies: ResMut<Colonies>,
    dins: Query<Entity, With<Din>>,
) {
    let Some(view) = view else {
        if colonies.grid.is_some() {
            *colonies = default();
            for din in &dins {
                commands.entity(din).despawn();
            }
        }
        return;
    };
    if colonies
        .grid
        .as_ref()
        .is_some_and(|g| g.ptr_eq(&std::sync::Arc::downgrade(&view.grid)))
    {
        return;
    }
    let top = modern::shore_top_m(Animal::Penguin);
    colonies.spots = colony_spots(&view.grid, &view.settings, top)
        .map(|(_, p)| p)
        .collect();
    colonies.grid = Some(std::sync::Arc::downgrade(&view.grid));
    for din in &dins {
        commands.entity(din).despawn();
    }
    let voice = crate::audio::Voice::of(crate::audio::Cue::PenguinColony);
    for &at_m in &colonies.spots {
        commands.spawn((Din, crate::audio::SoundLoop { voice, at_m }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colony_spot_belongs_to_one_tile() {
        let colonies = Colonies {
            grid: None,
            spots: vec![DVec3::new(30., 1., 70.)],
        };
        assert!(colonies.in_tile(DVec2::new(0., 60.), 32.).is_some());
        assert!(colonies.in_tile(DVec2::new(64., 60.), 32.).is_none());
    }
}
