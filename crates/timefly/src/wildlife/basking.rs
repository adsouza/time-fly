//! Turtles that sun themselves on the rocks at the water's edge ([`timefly_core::fauna::basking`]).
//! Whatever draws such rocks tells where they are ([`BaskingRocks`]); the turtles are set down as
//! its children, and go with it.

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use timefly_core::discoveries::Find;
use timefly_core::fauna::basking::{Basker, baskers};
use timefly_core::fauna::swimmers::Swimmer;
use timefly_wildlife::pond_turtle;

use super::coat::{self, Coat, CoatMaterial};
use crate::landmarks::{BaskingRock, BaskingRocks};
use crate::scene::TERRAIN_LAYER;
use crate::spotting::Spottable;

/// A turtle fades out between these distances (m).
const SHOWN_M: [f32; 2] = [110.0, 140.0];

/// A turtle on its rock.
#[derive(Component)]
pub struct Basking;

/// The turtle's mesh and coat, made with the first rocks.
#[derive(Default)]
pub(super) struct Turtle(Option<(Handle<Mesh>, Handle<CoatMaterial>)>);

/// Where the turtle `b` on `rock` lies, in the space of whatever draws the rock.
fn lying(rock: &BaskingRock, b: &Basker) -> Transform {
    Transform::from_translation(rock.top + Vec3::new(b.at.x, 0.0, b.at.y))
        .with_rotation(Quat::from_rotation_y(b.yaw))
        .with_scale(Vec3::splat(b.long_m))
}

/// Sets the turtles on the rocks that have just come in.
pub(super) fn settle(
    mut commands: Commands,
    rocks: Query<(Entity, &BaskingRocks), Added<BaskingRocks>>,
    mut turtle: Local<Turtle>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut coats: ResMut<Assets<CoatMaterial>>,
) {
    for (shore, rocks) in &rocks {
        let (mesh, coat) = turtle.0.get_or_insert_with(|| {
            (
                meshes.add(pond_turtle::basking()),
                coats.add(coat::material(Color::WHITE, Coat::default(), 0.0)),
            )
        });
        for rock in &rocks.0 {
            for b in baskers(rock.half_m, rock.toward, rock.seed) {
                commands.spawn((
                    Name::new("Basking turtle"),
                    Basking,
                    Spottable::new(Find::swimmer(Swimmer::PondTurtle), b.long_m),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(coat.clone()),
                    lying(rock, &b),
                    RenderLayers::layer(TERRAIN_LAYER),
                    VisibilityRange {
                        start_margin: 0.0..0.0,
                        end_margin: SHOWN_M[0]..SHOWN_M[1],
                        use_aabb: false,
                    },
                    NotShadowCaster,
                    ChildOf(shore),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turtles_come_with_their_rocks_and_go_with_them() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<CoatMaterial>()
            .add_systems(Update, settle);
        let rocks: Vec<BaskingRock> = (0..40)
            .map(|k: u32| BaskingRock {
                top: Vec3::new(k as f32 * 3.0, 0.4, 0.0),
                half_m: 1.0,
                toward: Vec2::Y,
                seed: k.wrapping_mul(0x85eb_ca6b),
            })
            .collect();
        let shore = app.world_mut().spawn(BaskingRocks(rocks.clone())).id();
        app.update();
        app.update();
        let world = app.world_mut();
        let turtles: Vec<Transform> = world
            .query_filtered::<&Transform, With<Basking>>()
            .iter(world)
            .copied()
            .collect();
        assert!((15..100).contains(&turtles.len()), "{}", turtles.len());
        for t in &turtles {
            let near = |r: &BaskingRock| r.top.distance(t.translation) < 0.75;
            assert!(rocks.iter().any(near));
            assert!((t.translation.y - 0.4).abs() < 1e-6);
            // It looks out over the water.
            assert!((t.rotation * Vec3::X).z > 0.7);
        }
        world.entity_mut(shore).despawn();
        assert_eq!(world.query::<&Basking>().iter(world).count(), 0);
    }
}
