//! The channels of the canals the terrain only paints ([`timefly_core::landmarks::channels`]),
//! built round the nymph in tiles while it swims in one: the silt of the bed, the walls in the
//! city's own brick or stone, and the things lost there over the years ([`super::finds`]).
//!
//! A tile is a lattice of points that know how far they are inside the water. Its triangles are cut
//! where that crosses zero: what is inside is bed, and the cut stands up as the wall. Where canals
//! meet each other or open water there is no cut, so no wall. A park's pool
//! ([`timefly_core::landmarks::pools`]) has a shore that slopes up to the surface and no wall.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3, IVec2};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use timefly_core::landmarks::channels::{FINDS_TILE_M, REACH_M, Wall, finds};
use timefly_core::region::grid::RegionSpec;
use timefly_landmarks::models::Finish;

use super::finds::FindAssets;
use super::submerged::{SubmergedMaterial, submerged_material};
use crate::application::dive::{DiveState, Waters};
use crate::application::flight::FlyEye;
use crate::application::view::{Canals, DrawnRegion};
use crate::landmarks::surface::{self, SurfaceMaterial};
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;

/// The side (m) of a tile: a tile of finds, so each tile brings its own.
const TILE_M: f64 = FINDS_TILE_M;
/// The lattice's step (m).
const STEP_M: f64 = 0.5;
const POINTS: usize = (TILE_M / STEP_M) as usize + 1;
/// Tiles are laid out to this many times the water's sight round the nymph.
const REACH_SIGHTS: f64 = 2.2;
/// Tiles laid in one frame at most.
const TILES_PER_FRAME: usize = 4;
/// The walls stand from this far (m) under the bed to this far over the water.
const WALL_UNDER_M: f32 = 0.3;
const WALL_OVER_M: f32 = 0.15;
/// The share of a Venetian wall, from the bed up, that is stone.
const ISTRIAN_FOOT: f32 = 0.55;

/// Linear colours of the silt.
const SILT: Vec3 = Vec3::new(0.060, 0.053, 0.036);
const PALE_SILT: Vec3 = Vec3::new(0.115, 0.100, 0.068);

/// A tile of a channel, and the region it was dug in: the nymph may travel to another year
/// without coming up.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ChannelTile(IVec2, RegionSpec);

/// The walls' materials, by what they are built of.
fn wall_finish(wall: Wall) -> [(Finish, [u8; 3]); 2] {
    match wall {
        Wall::Brick => [(Finish::Brick, [112, 66, 48]); 2],
        Wall::Istrian => [
            (Finish::Stone, [204, 198, 184]),
            (Finish::Brick, [158, 96, 70]),
        ],
        Wall::Granite => [(Finish::Stone, [134, 134, 130]); 2],
    }
}

/// A corner of the lattice.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Corner {
    /// Its place in the tile (m), `y` the bed's height over the tile's base.
    at: Vec3,
    /// How far (m) inside the water it is.
    inside: f32,
    /// The water's level over the tile's base (m).
    level: f32,
    /// How the bed climbs along `x` and `z` (m per m), but for its unevenness.
    climb: Vec2,
}

impl Corner {
    fn toward(&self, other: &Corner, t: f32) -> Corner {
        Corner {
            at: self.at.lerp(other.at, t),
            inside: self.inside + (other.inside - self.inside) * t,
            level: self.level + (other.level - self.level) * t,
            climb: self.climb.lerp(other.climb, t),
        }
    }
}

/// What a tile's lattice makes.
#[derive(Default)]
struct Shape {
    /// The bed's triangles.
    bed: Vec<[Corner; 3]>,
    /// The foot of each piece of wall, the water on its left as one looks from the first end to
    /// the second from above, and the water's level at each end.
    walls: Vec<[(Vec3, f32); 2]>,
}

/// Adds the triangle `corners` cut to what is inside the water.
fn cut(shape: &mut Shape, corners: [Corner; 3]) {
    let mut inside: Vec<Corner> = Vec::with_capacity(4);
    let mut edge: Vec<Corner> = Vec::with_capacity(2);
    for k in 0..3 {
        let (a, b) = (corners[k], corners[(k + 1) % 3]);
        if a.inside > 0.0 {
            inside.push(a);
        }
        if (a.inside > 0.0) != (b.inside > 0.0) {
            let at = a.toward(&b, a.inside / (a.inside - b.inside));
            inside.push(at);
            edge.push(at);
        }
    }
    for k in 2..inside.len() {
        shape.bed.push([inside[0], inside[k - 1], inside[k]]);
    }
    if let [a, b] = edge[..] {
        // From where the triangle's rim leaves the water to where it comes back in: with the
        // triangle's own turn that keeps the water on the left.
        let [a, b] = if corners[0].inside > 0.0 {
            [a, b]
        } else {
            [b, a]
        };
        shape.walls.push([(a.at, a.level), (b.at, b.level)]);
    }
}

/// The tile's shape from its lattice, row by row; `None` corners are open water, which has its own
/// bed.
fn shape_of(lattice: &[Option<Corner>]) -> Shape {
    let mut shape = Shape::default();
    for j in 0..POINTS - 1 {
        for i in 0..POINTS - 1 {
            let at = |di: usize, dj: usize| lattice[(j + dj) * POINTS + i + di];
            let (Some(a), Some(b), Some(c), Some(d)) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1))
            else {
                continue;
            };
            // Turning counter-clockwise seen from above (z runs toward the viewer).
            cut(&mut shape, [a, c, d]);
            cut(&mut shape, [a, d, b]);
        }
    }
    shape
}

/// A gentle unevenness of the bed (m) at `p` (region-local), the same from tile to tile.
fn bump(p: DVec2) -> f64 {
    let wave = |x: f64, z: f64, turn: f64| (x * turn.cos() + z * turn.sin() + 3.0 * turn).sin();
    0.05 * wave(1.3 * p.x, 1.3 * p.y, 0.7)
        + 0.04 * wave(2.1 * p.x, 2.1 * p.y, 2.2)
        + 0.03 * wave(4.3 * p.x, 4.3 * p.y, 4.1)
}

/// The tile's lattice, its heights over `base_m`.
fn lattice(waters: &Waters, tile: IVec2, base_m: f64) -> Vec<Option<Corner>> {
    let corner = tile.as_dvec2() * TILE_M;
    let mut corners: Vec<Option<Corner>> = (0..POINTS * POINTS)
        .map(|k| {
            let off = DVec2::new((k % POINTS) as f64, (k / POINTS) as f64) * STEP_M;
            let p = corner + off;
            if waters.is_open(p) {
                return None;
            }
            let (inside_m, depth_m, level_m) = waters
                .channel(p)
                .map_or((-REACH_M, 0.0, base_m), |(place, level_m)| {
                    (place.inside_m, place.depth_m, level_m)
                });
            let y = level_m - depth_m + bump(p) - base_m;
            Some(Corner {
                at: DVec3::new(off.x, y, off.y).as_vec3(),
                inside: inside_m as f32,
                level: (level_m - base_m) as f32,
                climb: Vec2::ZERO,
            })
        })
        .collect();
    let climbs: Vec<Vec2> = (0..corners.len()).map(|k| climb(&corners, k)).collect();
    for (corner, climb) in corners.iter_mut().zip(climbs) {
        if let Some(corner) = corner {
            corner.climb = climb;
        }
    }
    corners
}

/// How the bed climbs at the lattice's point `k`, from its neighbours in the water. A canal's is
/// level across; a pool's climbs to its shore.
fn climb(corners: &[Option<Corner>], k: usize) -> Vec2 {
    let (i, j) = (k % POINTS, k / POINTS);
    let along = |here: usize, step: usize| {
        let low = if here > 0 { k - step } else { k };
        let high = if here + 1 < POINTS { k + step } else { k };
        let ends = corners[low].zip(corners[high]);
        ends.filter(|(a, b)| a.inside > 0.0 && b.inside > 0.0)
            .map_or(0.0, |(a, b)| {
                let run = (high - low) as f32 / step as f32 * STEP_M as f32;
                (b.at.y - a.at.y) / run
            })
    };
    Vec2::new(along(i, 1), along(j, POINTS))
}

/// The bed's mesh, painted by its own unevenness; `corner` is the tile's place.
fn bed_mesh(shape: &Shape, corner: DVec2) -> Option<Mesh> {
    if shape.bed.is_empty() {
        return None;
    }
    let corners = || shape.bed.iter().flatten();
    let positions: Vec<Vec3> = corners().map(|c| c.at).collect();
    let normals: Vec<[f32; 3]> = corners()
        .map(|c| {
            Vec3::new(-c.climb.x, 1.0, -c.climb.y)
                .normalize()
                .to_array()
        })
        .collect();
    let colours: Vec<[f32; 4]> = positions
        .iter()
        .map(|p| {
            let at = corner + DVec2::new(f64::from(p.x), f64::from(p.z));
            let pale = (0.5 + 5.0 * bump(at * 0.63 + 17.0)).clamp(0.0, 1.0) as f32;
            SILT.lerp(PALE_SILT, pale).extend(1.0).to_array()
        })
        .collect();
    let indices = (0..positions.len() as u32).collect();
    Some(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices)),
    )
}

/// The walls between the shares `from` and `to` of their height. The courses are laid by the
/// region's own coordinates (`corner_m` the tile's place), so they run on from tile to tile.
fn wall_mesh(shape: &Shape, corner_m: DVec3, [from, to]: [f32; 2]) -> Option<Mesh> {
    if shape.walls.is_empty() {
        return None;
    }
    let mut positions: Vec<Vec3> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut indices = Vec::new();
    for [(a, a_level), (b, b_level)] in &shape.walls {
        let first = positions.len() as u32;
        // Into the water.
        let normal = Vec3::Y.cross(b - a).with_y(0.0).normalize_or(Vec3::X);
        for (foot, level) in [(a, a_level), (b, b_level)] {
            let low = foot.y - WALL_UNDER_M;
            let high = level + WALL_OVER_M;
            for share in [from, to] {
                positions.push(foot.with_y(low + (high - low) * share));
                normals.push(normal);
            }
        }
        indices.extend([0, 3, 2, 0, 1, 3].map(|k| first + k));
    }
    let place = |p: &Vec3| (p.as_dvec3() + corner_m).as_vec3();
    let uv: Vec<[f32; 2]> = positions.iter().map(|p| place(p).xy().to_array()).collect();
    let uv_b: Vec<[f32; 2]> = positions.iter().map(|p| [place(p).z, 0.0]).collect();
    Some(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, uv_b)
        .with_inserted_indices(Indices::U32(indices)),
    )
}

/// The channels' materials, made with the first tile.
#[derive(Default)]
pub(super) struct ChannelAssets {
    silt: Option<Handle<SubmergedMaterial>>,
    walls: Vec<(Finish, [u8; 3], Handle<SurfaceMaterial>)>,
    finds: Option<FindAssets>,
}

/// The tiles within `reach_m` of `eye`.
fn tiles_near(eye: DVec2, reach_m: f64) -> impl Iterator<Item = IVec2> {
    let lo = ((eye - reach_m) / TILE_M).floor().as_ivec2();
    let hi = ((eye + reach_m) / TILE_M).floor().as_ivec2();
    (lo.y..=hi.y).flat_map(move |y| (lo.x..=hi.x).map(move |x| IVec2::new(x, y)))
}

/// Builds the channel round the nymph while it is under a painted canal's water, and takes it away
/// after.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn dig_channels(
    mut commands: Commands,
    dive: Res<DiveState>,
    fly: FlyEye,
    region: Option<Res<DrawnRegion>>,
    canals: Option<Res<Canals>>,
    laid: Query<(Entity, &ChannelTile)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut submerged: ResMut<Assets<SubmergedMaterial>>,
    mut surfaces: ResMut<Assets<SurfaceMaterial>>,
    mut assets: Local<ChannelAssets>,
) {
    let scene = dive.view().zip(fly.spot()).zip(region).zip(canals);
    let Some((((water, spot), region), canals)) = scene.filter(|(_, c)| !c.channels.is_empty())
    else {
        for (tile, _) in &laid {
            commands.entity(tile).despawn();
        }
        return;
    };
    let eye = DVec2::new(spot.pos_m.x, spot.pos_m.z);
    let waters = Waters::new(&region.grid, None, eye).with_canals(Some(&canals));
    let spec = region.grid.spec;
    let mut wanted: HashMap<IVec2, f64> = tiles_near(eye, REACH_SIGHTS * water.murk.sight_m)
        .map(|tile| (tile, ((tile.as_dvec2() + 0.5) * TILE_M).distance(eye)))
        .collect();
    for (entity, tile) in &laid {
        if tile.1 != spec || wanted.remove(&tile.0).is_none() {
            commands.entity(entity).despawn();
        }
    }
    let mut missing: Vec<_> = wanted.into_iter().collect();
    missing.sort_by(|a, b| a.1.total_cmp(&b.1));
    let assets = &mut *assets;
    let silt = assets
        .silt
        .get_or_insert_with(|| submerged.add(submerged_material(0.95)))
        .clone();
    let year = region.grid.spec.snapshot.year();
    for (tile, _) in missing.into_iter().take(TILES_PER_FRAME) {
        let corner = tile.as_dvec2() * TILE_M;
        let middle = waters.channel(corner + TILE_M / 2.0);
        // Tiles far from any canal are remembered as laid, and empty.
        let base_m = middle.map_or(0.0, |(_, level_m)| level_m);
        let local_m = DVec3::new(corner.x, base_m, corner.y);
        let root = commands
            .spawn((
                Name::new("A canal's channel"),
                ChannelTile(tile, spec),
                ScatterAnchor { local_m },
                Transform::default(),
                Visibility::default(),
            ))
            .id();
        let near = [
            corner,
            corner + DVec2::X * TILE_M,
            corner + DVec2::Y * TILE_M,
            corner + TILE_M,
        ];
        let Some((place, _)) = middle.or_else(|| near.iter().find_map(|p| waters.channel(*p)))
        else {
            continue;
        };
        let shape = shape_of(&lattice(&waters, tile, base_m));
        let layer = RenderLayers::layer(TERRAIN_LAYER);
        if let Some(mesh) = bed_mesh(&shape, corner) {
            commands.spawn((
                ChildOf(root),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(silt.clone()),
                Transform::default(),
                layer.clone(),
                NotShadowCaster,
            ));
        }
        let parts = match place.city().map(|city| wall_finish(city.wall)) {
            None => Vec::new(),
            Some([foot, head]) if foot == head => vec![(foot, [0.0, 1.0])],
            Some([foot, head]) => {
                vec![(foot, [0.0, ISTRIAN_FOOT]), (head, [ISTRIAN_FOOT, 1.0])]
            }
        };
        for ((finish, colour), share) in parts {
            let Some(mesh) = wall_mesh(&shape, local_m, share) else {
                continue;
            };
            let known = assets
                .walls
                .iter()
                .find(|(f, c, _)| *f == finish && *c == colour)
                .map(|(.., handle)| handle.clone());
            let material = known.unwrap_or_else(|| {
                let handle = surfaces.add(surface::material(finish, colour));
                assets.walls.push((finish, colour, handle.clone()));
                handle
            });
            commands.spawn((
                ChildOf(root),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material),
                Transform::default(),
                layer.clone(),
                NotShadowCaster,
            ));
        }
        for lost in finds(&canals.channels, tile, year) {
            let Some(bed_m) = waters.column(lost.at).map(|c| c.bed_m + bump(lost.at)) else {
                continue;
            };
            let find = assets
                .finds
                .get_or_insert_with(|| FindAssets::new(&mut meshes, &mut submerged));
            let at = DVec3::new(lost.at.x, bed_m, lost.at.y) - local_m;
            commands.spawn((
                ChildOf(root),
                find.lying(&lost, at.as_vec3()),
                layer.clone(),
                NotShadowCaster,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lattice whose water is where `inside` is positive, 2 m deep.
    fn field(inside: impl Fn(f32, f32) -> f32) -> Vec<Option<Corner>> {
        (0..POINTS * POINTS)
            .map(|k| {
                let (x, z) = (
                    (k % POINTS) as f32 * STEP_M as f32,
                    (k / POINTS) as f32 * STEP_M as f32,
                );
                Some(Corner {
                    at: Vec3::new(x, -2.0, z),
                    inside: inside(x, z),
                    level: 0.0,
                    climb: Vec2::ZERO,
                })
            })
            .collect()
    }

    fn area(shape: &Shape) -> f32 {
        shape.bed.iter().map(up).sum()
    }

    /// The area of a piece of bed seen from above.
    fn up(t: &[Corner; 3]) -> f32 {
        let [a, b, c] = t.map(|c| c.at);
        0.5 * (b - a).cross(c - a).y
    }

    #[test]
    fn a_channel_has_a_bed_as_wide_as_its_water_between_two_walls() {
        // A channel 6 m wide along x.
        let shape = shape_of(&field(|_, z| 3.0 - (z - 5.0).abs()));
        let side = TILE_M as f32;
        assert!((area(&shape) - 6.0 * side).abs() < 0.6, "{}", area(&shape));
        let length: f32 = shape.walls.iter().map(|[a, b]| a.0.distance(b.0)).sum();
        assert!((length - 2.0 * side).abs() < 0.1, "{length}");
        // Every piece of bed looks up.
        for t in &shape.bed {
            assert!(up(t) >= -1e-6);
        }
    }

    #[test]
    fn the_walls_look_into_the_water() {
        // A round pool, so that walls run every way.
        let shape = shape_of(&field(|x, z| 3.7 - (x - 5.0).hypot(z - 5.0)));
        assert!(shape.walls.len() > 20);
        for [(a, _), (b, _)] in &shape.walls {
            if a.distance(*b) < 1e-3 {
                continue;
            }
            let normal = Vec3::Y.cross(*b - *a).normalize();
            let inward = Vec3::new(5.0, a.y, 5.0) - *a;
            assert!(normal.dot(inward) > 0.0, "{a} {b}");
        }
        let mesh = wall_mesh(&shape, DVec3::ZERO, [0.0, 1.0]).unwrap();
        let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let p = p.as_float3().unwrap();
        let n = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
        let n = n.as_float3().unwrap();
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("no indices");
        };
        for t in indices.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from_array(p[i as usize]));
            let face = (b - a).cross(c - a);
            assert!(face.dot(Vec3::from_array(n[t[0] as usize])) >= 0.0);
        }
    }

    #[test]
    fn a_sloping_bed_is_lit_as_a_slope() {
        let mut lattice = field(|_, _| 1.0);
        for corner in lattice.iter_mut().flatten() {
            corner.at.y = 0.6 * corner.at.x;
        }
        for k in [0, POINTS + 3, POINTS * POINTS - 1] {
            assert!(climb(&lattice, k).abs_diff_eq(Vec2::new(0.6, 0.0), 1e-4));
        }
    }

    #[test]
    fn there_is_no_wall_toward_open_water() {
        let mut lattice = field(|_, z| 3.0 - (z - 5.0).abs());
        for (k, corner) in lattice.iter_mut().enumerate() {
            if k % POINTS > POINTS / 2 {
                *corner = None;
            }
        }
        let shape = shape_of(&lattice);
        // Only the two side walls, along half the tile.
        assert!(!shape.walls.is_empty());
        for [(a, _), (b, _)] in &shape.walls {
            assert!((a.z - b.z).abs() < 1e-4, "{a} {b}");
            assert!(a.x.max(b.x) <= 0.5 * TILE_M as f32 + 1e-4);
        }
    }

    /// Under one of Amsterdam's canals the channel is built round the nymph, a few tiles a frame,
    /// with its bed, its walls and what was lost in it; it goes with the dive.
    #[test]
    fn a_channel_is_dug_round_the_nymph_and_goes_when_it_surfaces() {
        use bevy::ecs::system::RunSystemOnce;
        use timefly_core::flight::dive::Dive;
        use timefly_core::landmarks::canals::{State, for_region, shipped_courses};
        use timefly_core::landmarks::channels::Channels;
        use timefly_core::terrain::LodSettings;
        use timefly_core::water::{Column, Water};

        use crate::application::dive::WaterHere;
        use crate::application::flight::FlyState;

        let grid = timefly_shell::terrain::testkit::region(52.3745, 4.8845, 2026, |_, _| 1.0);
        let pieces = for_region(shipped_courses(), &grid.spec);
        let channels = Channels::new(&pieces);
        let at = pieces
            .iter()
            .filter(|p| p.look.state == State::Water)
            .map(|p| p.points[p.points.len() / 2])
            .find_map(|p| {
                // Beside the canal's wall: the murk hides it from the middle of a wide one.
                let mut across = (0..60).map(|k| p + DVec2::X * 0.5 * f64::from(k));
                across.find(|p| {
                    channels
                        .at(*p)
                        .is_some_and(|c| (0.1..1.5).contains(&c.inside_m))
                })
            })
            .expect("a canal to dive into");
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<SubmergedMaterial>()
            .init_asset::<SurfaceMaterial>()
            .add_systems(Update, dig_channels);
        let camera = app.world_mut().spawn_empty().id();
        let column = Column {
            bed_m: -1.5,
            level_m: 1.0,
        };
        app.insert_resource(DrawnRegion {
            grid,
            camera,
            settings: LodSettings::region(),
            holds_cloud: false,
        })
        .insert_resource(Canals { channels, pieces })
        .insert_resource(DiveState {
            dive: Dive::Under { held_s: 0.0 },
            water: Some(WaterHere::new(column, Water::Canal, 0.0)),
            ..default()
        })
        .insert_resource(FlyState {
            pos_m: DVec3::new(at.x, 0.0, at.y),
            ..default()
        });
        let tiles = |app: &mut App| {
            let world = app.world_mut();
            world.query::<&ChannelTile>().iter(world).count()
        };
        app.update();
        assert_eq!(tiles(&mut app), TILES_PER_FRAME);
        for _ in 0..200 {
            let before = tiles(&mut app);
            app.update();
            if tiles(&mut app) == before {
                break;
            }
        }
        let laid = tiles(&mut app);
        assert!(laid > TILES_PER_FRAME, "{laid}");
        let drawn = |beds: Query<(), With<MeshMaterial3d<SubmergedMaterial>>>,
                     walls: Query<(), With<MeshMaterial3d<SurfaceMaterial>>>| {
            (beds.iter().count(), walls.iter().count())
        };
        let (beds, walls) = app.world_mut().run_system_once(drawn).unwrap();
        assert!(beds > 0 && walls > 0, "{beds} beds, {walls} walls");

        app.world_mut().resource_mut::<DiveState>().dive = Dive::default();
        app.update();
        assert_eq!(tiles(&mut app), 0);
    }

    #[test]
    fn tiles_reach_as_far_as_one_sees() {
        let tiles: Vec<_> = tiles_near(DVec2::new(3.0, 3.0), 13.0).collect();
        assert_eq!(tiles.len(), 9);
        assert!(tiles.contains(&IVec2::ZERO));
    }
}
