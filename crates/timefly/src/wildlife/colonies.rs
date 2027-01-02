//! Penguin colonies, walrus haulouts and paddocks in the region: where each charted colony's
//! penguins gather ([`timefly_core::fauna::colonies`]), each haulout's walruses lie
//! ([`timefly_core::fauna::haulouts`]) and each paddock's herd grazes
//! ([`timefly_core::fauna::paddocks`]), and the groups the survey always puts there. Their marks
//! from altitude are [`super::marks`].

use super::*;
use timefly_core::fauna::colonies::colony_spots;
use timefly_core::fauna::haulouts::{HAULOUTS, charted, hauled_out};
use timefly_core::fauna::modern::Animal;
pub(crate) use timefly_shell::wildlife_bridge::Colonies;

/// Searches the shore of the next haulout charted in the region, if any is left.
fn look_for_haulouts(colonies: &mut Colonies, view: &PlantView) {
    let top = modern::shore_top_m(Animal::Walrus);
    while let Some(haulout) = HAULOUTS.get(colonies.looked_for) {
        colonies.looked_for += 1;
        if charted(&view.grid, haulout) {
            colonies
                .haulouts
                .extend(hauled_out(&view.grid, &view.settings, haulout, top));
            return;
        }
    }
}

/// A colony's din, heard while the camera is near its spot ([`crate::audio::SoundLoop`]).
#[derive(Component)]
pub(super) struct Din;

fn ensure_penned(
    penned: &[timefly_core::fauna::paddocks::Penned],
    models: Option<&mut Models>,
    assets: &mut ModelAssets,
) {
    if let Some(models) = models {
        for p in penned {
            models.ensure(
                model_index(timefly_core::fauna::Creature::Fossil(p.animal)),
                assets,
            );
        }
    }
}

/// Finds the region's colony spots when the region changes, and places a din at each.
pub(super) fn update(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    mut colonies: ResMut<Colonies>,
    dins: Query<Entity, With<Din>>,
    mut models: Option<ResMut<Models>>,
    mut assets: ModelAssets,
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
        look_for_haulouts(&mut colonies, &view);
        ensure_penned(&colonies.penned, models.as_deref_mut(), &mut assets);
        return;
    }
    let top = modern::shore_top_m(Animal::Penguin);
    colonies.spots = colony_spots(&view.grid, &view.settings, top)
        .map(|(_, p)| p)
        .collect();
    colonies.penned = timefly_core::fauna::paddocks::penned(&view.grid, &view.settings);
    ensure_penned(&colonies.penned, models.as_deref_mut(), &mut assets);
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
    use timefly_core::fauna::haulouts::HauledOut;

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
    fn a_penned_animal_belongs_to_one_tile() {
        use timefly_core::fauna::cenozoic::Species;
        use timefly_core::fauna::paddocks::Penned;
        let at = |x| Penned {
            animal: Species::Bison,
            at: DVec3::new(x, 1., 0.),
            yaw: 0.,
            seed: 0,
        };
        let colonies = Colonies {
            penned: vec![at(20.), at(70.)],
            ..default()
        };
        assert_eq!(colonies.penned_in_tile(DVec2::new(32., 0.), 32.), [at(20.)]);
        assert_eq!(colonies.penned_in_tile(DVec2::new(96., 0.), 32.), [at(70.)]);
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
