//! Draws the nets, hoops, walls and fences of the mapped courts near the camera
//! ([`timefly_settlement::courts`] models them): one mesh per colour a block, and one more for
//! its netting, which has a texture of cords or wire with clear gaps between them. People are at
//! tennis on some of them ([`players`]), and in and round the pools ([`timefly_settlement::pools`]).

use std::collections::{HashMap, HashSet};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use timefly_core::flight::obstacles::{Obstacle, clear_height_m};
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::bathing::bathed_in;
use timefly_people::bathers::Act;
use timefly_settlement::courts::{
    BUILT_PER_FRAME, KEEP_M, MESH_CELLS, Netting, Part, PlacedCourts, SEEN_M, SPAWN_M, model,
    obstacles,
};
use timefly_settlement::playgrounds::Colour;
use timefly_settlement::pools;
use timefly_shell::bathers::Bathers;

use super::tiles::{SettlementTileKey, SettlementTiles, ShownTile};
use crate::landmarks::pond::{self, PondMaterial};
use crate::scene::obstacles::SurveyObstacles;
use crate::scene::{PlantView, TERRAIN_LAYER};
use crate::textures::{TEXTURE_PX, linear_mip, mip_chain, rgba_layer, texture_array};

pub(super) mod players;

/// The blocks built near the camera, by their tile's entity and their index in the tile.
#[derive(Default)]
pub(super) struct Drawn {
    built: HashMap<(Entity, usize), Entity>,
    stands: Stands,
    water: Option<Handle<PondMaterial>>,
}

/// What draws the parts of courts and of backstops: their materials, by colour, solid and netting.
#[derive(Default)]
pub(super) struct Stands {
    materials: HashMap<(Colour, bool), Handle<StandardMaterial>>,
    netting: Option<Handle<Image>>,
}

/// Where meshes, materials and images are kept.
pub(super) type Stores<'a> = (
    &'a mut Assets<Mesh>,
    &'a mut Assets<StandardMaterial>,
    &'a mut Assets<Image>,
);

type Queued<'a> = (f64, (Entity, usize), DVec2, &'a ShownTile);

/// Builds the blocks within [`SPAWN_M`] of the camera (at most [`BUILT_PER_FRAME`] a frame,
/// nearest first) and drops those past [`KEEP_M`].
pub(super) fn draw(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    (mut materials, mut waters): (
        ResMut<Assets<StandardMaterial>>,
        ResMut<Assets<PondMaterial>>,
    ),
    mut images: ResMut<Assets<Image>>,
    mut drawn: Local<Drawn>,
) {
    let Some(view) = view else {
        return;
    };
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut wanted = HashSet::new();
    let mut queue = Vec::new();
    for tile in tiles.shown() {
        sort_tile(tile, eye, &drawn.built, &mut wanted, &mut queue);
    }
    drawn.built.retain(|id, entity| {
        let keep = wanted.contains(id);
        if !keep {
            commands.entity(*entity).try_despawn();
        }
        keep
    });
    queue.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, id, anchor, tile) in queue.into_iter().take(BUILT_PER_FRAME) {
        let courts = &tile.layout.courts[id.1];
        let entity = build(
            &mut commands,
            (&mut meshes, &mut materials, &mut images),
            &mut drawn,
            (id.0, anchor, courts),
        );
        if let Some(water) = pools::water(courts) {
            let water = Mesh3d(meshes.add(water.mesh()));
            let look = drawn
                .water
                .get_or_insert_with(|| waters.add(pond::clear(pools::WATER)));
            fill(
                &mut commands,
                (&view.grid, &tile.obstacles),
                (entity, courts),
                (water, MeshMaterial3d(look.clone())),
            );
        }
        drawn.built.insert(id, entity);
    }
}

/// Sorts one shown tile's blocks: built ones within [`KEEP_M`] of the `eye` are `wanted`,
/// unbuilt ones within [`SPAWN_M`] join the `queue`.
fn sort_tile<'a>(
    (key, tile): (&SettlementTileKey, &'a ShownTile),
    eye: DVec2,
    built: &HashMap<(Entity, usize), Entity>,
    wanted: &mut HashSet<(Entity, usize)>,
    queue: &mut Vec<Queued<'a>>,
) {
    if key.distance_m(eye) > KEEP_M {
        return;
    }
    let anchor = DVec2::from(key.rect().min_m);
    for (i, courts) in tile.layout.courts.iter().enumerate() {
        let dist = DVec2::from(courts.rect.centre).distance(eye);
        let id = (tile.entity, i);
        if built.contains_key(&id) {
            if dist <= KEEP_M {
                wanted.insert(id);
            }
        } else if dist <= SPAWN_M {
            queue.push((dist, id, anchor, tile));
        }
    }
}

/// Builds one block of courts under its tile's entity.
fn build(
    commands: &mut Commands,
    stores: Stores,
    drawn: &mut Drawn,
    (tile, anchor, courts): (Entity, DVec2, &PlacedCourts),
) -> Entity {
    let mut parent = commands.spawn((
        courts.transform(anchor),
        Visibility::Inherited,
        ChildOf(tile),
    ));
    if let Some(wall) = obstacles(courts) {
        parent.insert(SurveyObstacles::new(vec![wall]));
    }
    if let Some(playing) = players::playing(courts) {
        parent.insert(playing);
    }
    let parent = parent.id();
    drawn.stands.put(commands, stores, parent, model(courts));
    parent
}

impl Stands {
    /// Puts a model's `parts` under `parent`.
    pub fn put(
        &mut self,
        commands: &mut Commands,
        (meshes, materials, images): Stores,
        parent: Entity,
        parts: Vec<Part>,
    ) {
        let netting = self
            .netting
            .get_or_insert_with(|| images.add(netting_image()));
        for part in parts {
            let mut spawn = |mesh: Mesh, net: bool| {
                let material = self.materials.entry((part.colour, net)).or_insert_with(|| {
                    let solid = crate::landmarks::material(part.colour);
                    materials.add(if net {
                        netting_material(solid, netting.clone())
                    } else {
                        solid
                    })
                });
                let child = (
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(material.clone()),
                    Transform::default(),
                    RenderLayers::layer(TERRAIN_LAYER),
                    VisibilityRange::abrupt(0.0, SEEN_M),
                    ChildOf(parent),
                );
                if net {
                    commands.spawn((child, NotShadowCaster));
                } else {
                    commands.spawn(child);
                }
            };
            if !part.solid.is_empty() {
                spawn(part.solid.mesh(), false);
            }
            if !part.mesh.corners.is_empty() {
                spawn(netting_mesh(&part.mesh), true);
            }
        }
    }
}

/// Fills the `pool` with its water, and with people where they bathe, clear of its tile's
/// `buildings`.
fn fill(
    commands: &mut Commands,
    (grid, buildings): (&RegionGrid, &[Obstacle]),
    (entity, pool): (Entity, &PlacedCourts),
    water: (Mesh3d, MeshMaterial3d<PondMaterial>),
) {
    commands.spawn((
        water,
        Transform::default(),
        RenderLayers::layer(TERRAIN_LAYER),
        VisibilityRange::abrupt(0.0, SEEN_M),
        NotShadowCaster,
        ChildOf(entity),
    ));
    let [x, z] = pool.rect.centre;
    let (lat, lon) = geo_to_latlon(render_to_geo(grid.spec.frame().local_to_dir(x, z)));
    if bathed_in(lat, lon) {
        let place = pool.transform(DVec2::ZERO);
        let mut all = pools::bathers(pool);
        all.retain(|one| {
            let reach = if let Act::Laps { long, .. } = one.act {
                0.5 * long
            } else {
                0.0
            };
            [-reach, 0.0, reach].into_iter().all(|ahead| {
                let way = Quat::from_rotation_y(one.yaw) * Vec3::X * ahead;
                let p = place.transform_point(one.at + way).as_dvec3() + DVec3::Y;
                clear_height_m(p, 0.5, buildings) <= p.y
            })
        });
        let all = Bathers::at(grid, DVec2::new(x, z), &all);
        commands.entity(entity).insert(all);
    }
}

fn netting_material(solid: StandardMaterial, cords: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(cords),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..solid
    }
}

/// The netting's texture: white, clear but for the cords round its square openings. Its smaller
/// levels keep the cords' share of the whole, so a far net is a thin veil.
fn netting_image() -> Image {
    let cell = TEXTURE_PX as usize / MESH_CELLS;
    let pixels = rgba_layer(|x, y| {
        let cord = |k: u32| (k as usize) % cell < cell / 8;
        [255, 255, 255, if cord(x) || cord(y) { 255 } else { 0 }]
    });
    texture_array(&[mip_chain(&pixels, linear_mip)], TextureFormat::Rgba8Unorm)
}

fn netting_mesh(netting: &Netting) -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    for (p, uv) in netting.corners.iter().zip(&netting.uv) {
        let normal = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::X);
        for k in [0, 1, 2, 0, 2, 3] {
            positions.push(p[k].to_array());
            normals.push(normal.to_array());
            uvs.push(uv[k].to_array());
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;
    use timefly_core::settlement::city::courts::{Courts, Layout, Look};
    use timefly_core::settlement::layout::OrientedRect;
    use timefly_core::terrain::LodSettings;
    use timefly_settlement::tiles::TileLayout;

    use crate::settlement::scene_tests::{region, shown_tile};

    fn courts(x: f64, layout: Layout) -> PlacedCourts {
        let rect = OrientedRect {
            centre: [x, 200.0],
            half: [18.0, 8.5],
            yaw: 0.3,
        };
        let courts = Courts {
            layout,
            look: Look::Green,
            count: [1, 1],
            fenced: false,
        };
        PlacedCourts::new(rect, courts, |_, _| 3.0, |_, _| false)
    }

    /// How many blocks stand after a frame, and how many of them are solid.
    fn standing(app: &mut App) -> (usize, usize) {
        app.update();
        let world = app.world_mut();
        let mut blocks = world.query_filtered::<&Children, Without<ShownMark>>();
        let blocks = blocks.iter(world).count();
        let solid = world.query::<&SurveyObstacles>().iter(world).count();
        (blocks, solid)
    }

    /// Marks the tile's entity, whose children the blocks are.
    #[derive(Component)]
    struct ShownMark;

    /// The blocks near the camera stand, a handball wall solid; they go once it is far away.
    #[test]
    fn courts_stand_near_the_camera() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<PondMaterial>()
            .init_asset::<Image>()
            .init_resource::<SettlementTiles>()
            .add_systems(Update, draw);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let entity = app.world_mut().spawn(ShownMark).id();
        let layout = TileLayout {
            billboards: Vec::new(),
            courts: vec![
                courts(100.0, Layout::Tennis),
                courts(200.0, Layout::Handball),
                courts(1_500.0, Layout::Basketball),
            ],
            ..default()
        };
        let tile = shown_tile(key, entity, layout);
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.insert(key, tile);
        assert_eq!(standing(&mut app), (0, 0), "no camera is in the region");

        let grid = region(40.7, -74.0, 2026, |_, _| 5.0);
        for (x, expected) in [(150.0, (2, 1)), (850.0, (3, 1)), (1_600.0, (1, 0))] {
            app.insert_resource(PlantView {
                grid: grid.clone(),
                settings: LodSettings::region(),
                camera_local_m: DVec3::new(x, 50.0, 200.0),
                heading: DVec2::X,
            });
            assert_eq!(standing(&mut app), expected, "from {x}");
        }
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        assert!(materials.iter().any(|(_, m)| {
            m.alpha_mode == AlphaMode::Blend && m.cull_mode.is_none() && m.double_sided
        }));
    }

    /// A pool is filled, and has people in it where they bathe in public.
    #[test]
    fn a_pool_has_water_and_people() {
        for (lat, lon, peopled) in [(40.7, -74.0, true), (24.86, 67.0, false)] {
            let mut world = World::new();
            let pool = courts(100.0, Layout::Pool);
            let entity = world.spawn_empty().id();
            let grid = region(lat, lon, 2026, |_, _| 5.0);
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let mut commands = Commands::new(&mut queue, &world);
            fill(&mut commands, (&grid, &[]), (entity, &pool), default());
            queue.apply(&mut world);
            assert_eq!(world.get::<Children>(entity).unwrap().len(), 1);
            assert_eq!(world.get::<Bathers>(entity).is_some(), peopled);
        }
    }

    /// The netting is mostly gaps, and its smallest level a thin veil of the same colour.
    #[test]
    fn netting_is_mostly_gaps() {
        let image = netting_image();
        let texels = image.data.as_ref().unwrap().as_chunks::<4>().0;
        let clear = texels[..(TEXTURE_PX * TEXTURE_PX) as usize]
            .iter()
            .filter(|t| t[3] == 0)
            .count() as f32
            / (TEXTURE_PX * TEXTURE_PX) as f32;
        assert!((0.7..0.8).contains(&clear), "{clear}");
        let last = texels.last().unwrap();
        assert_eq!(last[..3], [255; 3]);
        assert!((50..70).contains(&last[3]), "{last:?}");
    }
}
