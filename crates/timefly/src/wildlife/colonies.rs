//! Penguin colonies and walrus haulouts in the region: where each charted colony's penguins gather
//! ([`timefly_core::fauna::colonies`]) and each haulout's walruses lie
//! ([`timefly_core::fauna::haulouts`]), and the groups the survey always puts there. Their marks
//! from altitude are [`super::marks`].

use super::*;
use timefly_core::fauna::colonies::colony_spots;
use timefly_core::fauna::haulouts::{HAULOUTS, HauledOut, charted, hauled_out};
use timefly_core::fauna::modern::Animal;
use timefly_core::region::grid::RegionGrid;

/// The colonies' spots and the haulouts in the current region (region-local m), worked out once
/// per region: the colonies at once, the haulouts one a frame, as each may search a long shore.
#[derive(Resource, Default)]
pub(crate) struct Colonies {
    grid: Option<std::sync::Weak<RegionGrid>>,
    pub spots: Vec<DVec3>,
    pub haulouts: Vec<HauledOut>,
    /// How many of [`HAULOUTS`] have been looked for.
    looked_for: usize,
}

impl Colonies {
    /// The spot of a colony inside the square `half` metres either side of `centre`, if any.
    pub fn in_tile(&self, centre: DVec2, half: f64) -> Option<DVec3> {
        self.spots
            .iter()
            .copied()
            .find(|s| (s.xz() - centre).abs().max_element() <= half)
    }

    /// The leaders of the haulouts' groups inside the same square.
    pub fn hauled_out_in_tile(&self, centre: DVec2, half: f64) -> Vec<DVec3> {
        self.haulouts
            .iter()
            .flat_map(|h| &h.groups)
            .copied()
            .filter(|s| (s.xz() - centre).abs().max_element() < half)
            .collect()
    }

    /// Whether every haulout has been looked for in the region.
    pub fn settled(&self) -> bool {
        self.looked_for >= HAULOUTS.len()
    }

    /// Searches the shore of the next haulout charted in the region, if any is left.
    fn look_for_haulouts(&mut self, view: &PlantView) {
        let top = modern::shore_top_m(Animal::Walrus);
        while let Some(haulout) = HAULOUTS.get(self.looked_for) {
            self.looked_for += 1;
            if charted(&view.grid, haulout) {
                self.haulouts
                    .extend(hauled_out(&view.grid, &view.settings, haulout, top));
                return;
            }
        }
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
        colonies.look_for_haulouts(&view);
        return;
    }
    let top = modern::shore_top_m(Animal::Penguin);
    colonies.spots = colony_spots(&view.grid, &view.settings, top)
        .map(|(_, p)| p)
        .collect();
    colonies.haulouts.clear();
    colonies.looked_for = 0;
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
            spots: vec![DVec3::new(30., 1., 70.)],
            ..default()
        };
        assert!(colonies.in_tile(DVec2::new(0., 60.), 32.).is_some());
        assert!(colonies.in_tile(DVec2::new(64., 60.), 32.).is_none());
    }

    #[test]
    fn a_haulouts_groups_belong_to_their_own_tiles() {
        use timefly_core::fauna::haulouts::Herd;
        let at = [20., 40., 95.].map(|x| DVec3::new(x, 1., 0.));
        let colonies = Colonies {
            haulouts: vec![HauledOut {
                herd: Herd::Tens,
                groups: at.to_vec(),
            }],
            ..default()
        };
        assert_eq!(
            colonies.hauled_out_in_tile(DVec2::new(32., 0.), 32.),
            at[..2]
        );
        assert_eq!(
            colonies.hauled_out_in_tile(DVec2::new(96., 0.), 32.),
            at[2..]
        );
        assert!(!colonies.settled());
    }
}
