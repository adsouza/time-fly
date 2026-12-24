//! Turtles that sun themselves on the rocks at the water's edge ([`timefly_core::fauna::basking`]).
//! Whatever draws such rocks tells where they are ([`BaskingRocks`]); the turtles are set down as
//! its children, and go with it. A tidal river's boulders have some too, set down with their tile
//! of plants ([`settle_on_boulders`]).

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use timefly_core::discoveries::Find;
use timefly_core::fauna::basking::{Basker, baskers, boulder_baskers};
use timefly_core::fauna::swimmers::Swimmer;
use timefly_core::vegetation::kinds::SizeClass;
use timefly_core::vegetation::place::Plant;
use timefly_wildlife::pond_turtle;

use super::coat::{self, Coat, CoatMaterial};
use crate::boulders::BoulderTops;
use crate::landmarks::{BaskingRock, BaskingRocks};
use crate::plants::PlantTiles;
use crate::render_origin::RenderOrigin;
use crate::scatter::{ScatterAnchor, ScatterInstance};
use crate::scene::{PlantView, TERRAIN_LAYER};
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

impl Turtle {
    /// The basking turtle `b`, lying as `at` says on what draws its rock.
    fn lying(
        &mut self,
        b: &Basker,
        at: Transform,
        meshes: &mut Assets<Mesh>,
        coats: &mut Assets<CoatMaterial>,
    ) -> impl Bundle {
        let (mesh, coat) = self.0.get_or_insert_with(|| {
            (
                meshes.add(pond_turtle::basking()),
                coats.add(coat::material(Color::WHITE, Coat::default(), 0.0)),
            )
        });
        (
            Name::new("Basking turtle"),
            Basking,
            Spottable::new(Find::swimmer(Swimmer::PondTurtle), b.long_m),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(coat.clone()),
            at,
            RenderLayers::layer(TERRAIN_LAYER),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: SHOWN_M[0]..SHOWN_M[1],
                use_aabb: false,
            },
            NotShadowCaster,
        )
    }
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
        for rock in &rocks.0 {
            for b in baskers(rock.half_m, rock.toward, rock.seed) {
                let turtle = turtle.lying(&b, lying(rock, &b), &mut meshes, &mut coats);
                commands.spawn((turtle, ChildOf(shore)));
            }
        }
    }
}

/// A tile of boulders whose turtles have been set down.
#[derive(Component)]
pub(super) struct Settled;

/// No turtle lies on ground steeper than this (rise over run).
const STEEPEST: f32 = 0.7;

/// How the turtle `b` lies on the boulder `i`, from the point `i` is placed from: along the slope
/// of the rock under it. `None` where that is too steep, or falls away.
fn lying_on_boulder(tops: &BoulderTops, i: &ScatterInstance, b: &Basker) -> Option<Transform> {
    let turn = Quat::from_rotation_y(b.yaw);
    let reach = 0.35 * b.long_m;
    let under = |along: Vec3| {
        let off = turn * along * reach;
        tops.height_m(i, b.at + off.xz())
    };
    let [fore, aft] = [under(Vec3::X)?, under(Vec3::NEG_X)?];
    let [right, left] = [under(Vec3::Z)?, under(Vec3::NEG_Z)?];
    let rise = Vec2::new(fore - aft, right - left) / (2.0 * reach);
    if rise.length() > STEEPEST {
        return None;
    }
    let up = turn * Vec3::new(-rise.x, 1.0, -rise.y).normalize();
    let y = 0.25 * (fore + aft + right + left);
    Some(
        Transform::from_translation(i.translation + Vec3::new(b.at.x, y, b.at.y))
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, up) * turn)
            .with_scale(Vec3::splat(b.long_m)),
    )
}

/// The boulder `p` as its pool draws it, placed from `p` itself.
fn drawn(p: &Plant) -> ScatterInstance {
    ScatterInstance {
        translation: Vec3::ZERO,
        scale: p.height_m,
        yaw: p.yaw,
        tag: ScatterInstance::tag_of(0.0, p.seed),
    }
}

/// Sets the turtles on a tidal river's boulders as their tiles come near.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn settle_on_boulders(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<PlantTiles>>,
    settled: Query<(), With<Settled>>,
    origin: Option<Res<RenderOrigin>>,
    tops: Local<BoulderTops>,
    mut turtle: Local<Turtle>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut coats: ResMut<Assets<CoatMaterial>>,
) {
    let (Some(view), Some(tiles)) = (view, tiles) else {
        return;
    };
    let same = |g| std::sync::Arc::ptr_eq(g, &view.grid);
    if !tiles.grid().is_some_and(same) {
        return;
    }
    let origin = origin.as_deref().copied().unwrap_or_default();
    let near = |t: &&crate::plants::tiles::PlacedTile| {
        t.key.class == SizeClass::Boulder
            && t.shown
            && t.nearest_m(view.camera_local_m) < f64::from(SHOWN_M[1])
            && !settled.contains(t.entity)
    };
    for tile in tiles.placed().filter(near) {
        commands.entity(tile.entity).insert(Settled);
        for boulder in tile.plants.iter() {
            for b in boulder_baskers(&view.grid, boulder) {
                let Some(at) = lying_on_boulder(&tops, &drawn(boulder), &b) else {
                    continue;
                };
                let turtle = turtle.lying(&b, at, &mut meshes, &mut coats);
                commands.spawn((
                    Transform::from_translation(origin.to_render(boulder.local_m)),
                    Visibility::default(),
                    ScatterAnchor {
                        local_m: boulder.local_m,
                    },
                    ChildOf(tile.entity),
                    children![turtle],
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turtle_lies_along_the_top_of_its_boulder() {
        let tops = BoulderTops::default();
        let (mut asked, mut lie) = (0, 0);
        for seed in (0..400u32).map(|k| k.wrapping_mul(0x85eb_ca6b)) {
            let i = ScatterInstance {
                translation: Vec3::new(3.0, 1.0, -2.0),
                scale: 1.2,
                yaw: seed as f32 * 1e-6,
                tag: ScatterInstance::tag_of(0.0, seed),
            };
            for b in baskers(0.8 * i.scale, Vec2::Y, seed) {
                asked += 1;
                let Some(at) = lying_on_boulder(&tops, &i, &b) else {
                    continue;
                };
                lie += 1;
                // On the rock's upper half, belly down, looking out over the water.
                let up = at.translation.y - i.translation.y;
                assert!((0.5..1.25).contains(&up), "{up} m up");
                assert!((at.rotation * Vec3::Y).y > 0.8);
                assert!((at.rotation * Vec3::X).z > 0.5);
                // Its four sides rest within a few centimetres of the rock.
                for side in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                    let foot = at.translation + at.rotation * side * 0.35 * b.long_m;
                    let off = foot - i.translation;
                    let rock = tops.height_m(&i, off.xz()).expect("over the rock");
                    assert!((off.y - rock).abs() < 0.06, "{} m off", off.y - rock);
                }
            }
        }
        assert!(asked > 200 && lie * 3 > asked * 2, "{lie} of {asked}");
    }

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
