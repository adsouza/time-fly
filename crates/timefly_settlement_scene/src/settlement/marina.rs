//! Draws the marinas' small craft ([`timefly_settlement::marina`]). The settlement tiles moor them
//! in their survey chunks; this builds a chunk's boats, one mesh per colour, in full near the
//! camera and plainly out to the survey's range, and gives the near ones their colliders.

use std::collections::{HashMap, HashSet};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_settlement::marina::{BUILT_PER_FRAME, Colour, FULL_M, Moored, model, obstacles};
use timefly_settlement::survey::{CHUNK_M, MESH_RANGE_M};

use super::tiles::{SettlementTileKey, SettlementTiles, ShownTile};
use crate::landmarks::AFLOAT_DEPTH_BIAS;
use crate::scene::obstacles::SurveyObstacles;
use crate::scene::{PlantView, TERRAIN_LAYER};

/// Full boats are built this far (m) before they show and kept as far again after.
const AHEAD_M: f64 = 150.0;

/// A chunk of a tile's boats, in full or plain.
type ChunkId = (Entity, i32, i32, bool);

#[derive(Default)]
pub(super) struct Drawn {
    built: HashMap<ChunkId, Entity>,
    materials: HashMap<Colour, Handle<StandardMaterial>>,
}

struct Queued<'a> {
    dist: f64,
    id: ChunkId,
    /// Its middle, at its boats' height: a [`VisibilityRange`] measures from there.
    centre: DVec3,
    tile_origin: DVec2,
    boats: &'a [Moored],
}

impl Queued<'_> {
    /// The height (m) its boats hang from.
    fn height(&self) -> f32 {
        (self.centre.y - timefly_core::terrain::curvature_drop_m(self.dist)) as f32
    }
}

/// Builds the boats of the chunks in range (at most [`BUILT_PER_FRAME`] a frame, nearest first)
/// and drops those out of it.
pub(super) fn draw(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut transforms: Query<&mut Transform, With<Marina>>,
    mut drawn: Local<Drawn>,
) {
    let Some(view) = view else {
        return;
    };
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut wanted = HashSet::new();
    let mut queue = Vec::new();
    for tile in tiles.shown() {
        for chunk in in_range(tile, eye, &drawn.built) {
            wanted.insert(chunk.id);
            let Some(&entity) = drawn.built.get(&chunk.id) else {
                queue.push(chunk);
                continue;
            };
            // As the docks', the drop follows the eye.
            let y = chunk.height();
            if let Ok(mut transform) = transforms.get_mut(entity)
                && transform.translation.y != y
            {
                transform.translation.y = y;
            }
        }
    }
    drawn.built.retain(|id, entity| {
        let keep = wanted.contains(id);
        if !keep {
            commands.entity(*entity).try_despawn();
        }
        keep
    });
    queue.sort_by(|a, b| a.dist.total_cmp(&b.dist));
    for chunk in queue.into_iter().take(BUILT_PER_FRAME) {
        let entity = build(
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut drawn.materials,
            &chunk,
        );
        drawn.built.insert(chunk.id, entity);
    }
}

/// The entity a chunk's boats hang from.
#[derive(Component)]
pub(super) struct Marina;

/// The chunks of boats wanted of one tile: every one in the survey's range plainly, and the near
/// ones in full too.
fn in_range<'a>(
    (key, tile): (&SettlementTileKey, &'a ShownTile),
    eye: DVec2,
    built: &HashMap<ChunkId, Entity>,
) -> Vec<Queued<'a>> {
    if key.distance_m(eye) > MESH_RANGE_M + CHUNK_M {
        return Vec::new();
    }
    let tile_origin = DVec2::from(key.rect().min_m);
    let mut out = Vec::new();
    for (&(cx, cz), chunk) in tile.layout.survey.chunks.iter() {
        if chunk.boats.is_empty() {
            continue;
        }
        let centre = (DVec2::new(f64::from(cx), f64::from(cz)) + 0.5) * CHUNK_M;
        let dist = eye.distance(centre);
        let heights: f64 = chunk.boats.iter().map(|b| f64::from(b.at.y)).sum();
        let centre = DVec3::new(centre.x, heights / chunk.boats.len() as f64, centre.y);
        for full in [false, true] {
            let id = (tile.entity, cx, cz, full);
            let reach = match (full, built.contains_key(&id)) {
                (false, _) => MESH_RANGE_M,
                (true, false) => f64::from(FULL_M) + AHEAD_M,
                (true, true) => f64::from(FULL_M) + 2.0 * AHEAD_M,
            };
            if dist <= reach {
                out.push(Queued {
                    dist,
                    id,
                    centre,
                    tile_origin,
                    boats: &chunk.boats,
                });
            }
        }
    }
    out
}

/// Builds one chunk's boats under its tile's entity.
fn build(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    cache: &mut HashMap<Colour, Handle<StandardMaterial>>,
    chunk: &Queued,
) -> Entity {
    let full = chunk.id.3;
    let offset = chunk.centre.xz() - chunk.tile_origin;
    let mut parent = commands.spawn((
        Marina,
        Transform::from_xyz(offset.x as f32, chunk.height(), offset.y as f32),
        Visibility::Inherited,
        ChildOf(chunk.id.0),
    ));
    if full {
        parent.insert(SurveyObstacles::new(obstacles(chunk.boats)));
    }
    let parent = parent.id();
    // The two levels meet at one distance from the chunk's middle, where both meshes stand.
    let range = if full {
        VisibilityRange::abrupt(0.0, FULL_M)
    } else {
        VisibilityRange::abrupt(FULL_M, MESH_RANGE_M as f32 + CHUNK_M as f32)
    };
    for (colour, builder) in model(chunk.boats, chunk.centre, full) {
        let material = cache.entry(colour).or_insert_with(|| {
            materials.add(StandardMaterial {
                depth_bias: AFLOAT_DEPTH_BIAS,
                ..crate::landmarks::material(colour)
            })
        });
        commands.spawn((
            Mesh3d(meshes.add(builder.mesh())),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            RenderLayers::layer(TERRAIN_LAYER),
            // Water shows no shadows, and each caster is a draw more per cascade.
            NotShadowCaster,
            range.clone(),
            ChildOf(parent),
        ));
    }
    parent
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;
    use bevy::camera::primitives::MeshAabb;
    use timefly_core::settlement::marinas::Craft;

    /// Lake Titicaca's height, more than the boats are drawn from.
    const LAKE_M: f32 = 3812.0;

    #[test]
    fn near_boats_are_solid_and_the_levels_meet() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        let tile = app.world_mut().spawn_empty().id();
        let boats = [Moored {
            at: Vec3::new(200.0, LAKE_M, 200.0),
            yaw: 0.0,
            length_m: 10.0,
            beam_m: 3.2,
            craft: Craft::Sloop,
            seed: 3,
        }];
        let mut cache = HashMap::new();
        for full in [false, true] {
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let world = app.world_mut();
            world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                world.resource_scope(|world, mut materials: Mut<Assets<StandardMaterial>>| {
                    let chunk = Queued {
                        dist: 0.0,
                        id: (tile, 0, 0, full),
                        centre: DVec3::new(200.0, f64::from(LAKE_M), 200.0),
                        tile_origin: DVec2::ZERO,
                        boats: &boats,
                    };
                    let mut commands = Commands::new(&mut queue, world);
                    build(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        &mut cache,
                        &chunk,
                    );
                });
            });
            queue.apply(app.world_mut());
        }
        let world = app.world_mut();
        let solid = world.query::<&SurveyObstacles>().iter(world).count();
        assert_eq!(solid, 1, "only the near boats are bumped into");
        let ranges: Vec<_> = world.query::<&VisibilityRange>().iter(world).collect();
        assert!(ranges.iter().all(|r| r.is_abrupt()));
        for edge in [0.0, FULL_M] {
            assert!(ranges.iter().any(|r| r.start_margin.start == edge));
        }
        // The ranges measure from the boats' own height, however high their lake.
        let mut hung = world.query_filtered::<&Transform, With<Marina>>();
        assert!(hung.iter(world).all(|t| t.translation.y == LAKE_M));
        let meshes = world.resource::<Assets<Mesh>>();
        assert!(meshes.iter().all(|(_, m)| {
            let bounds = m.get_aabb().unwrap();
            bounds.center.y.abs() < 20.0
        }));
        let materials = world.resource::<Assets<StandardMaterial>>();
        assert!(
            materials
                .iter()
                .all(|(_, m)| m.depth_bias == AFLOAT_DEPTH_BIAS)
        );
    }
}
