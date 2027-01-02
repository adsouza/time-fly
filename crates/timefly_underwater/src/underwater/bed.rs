//! The bed round the nymph: what it is made of ([`BedHere`], which the ground's paint reads) and
//! the pebbles, cobbles and shells that lie on it, laid in tiles as the nymph comes near. The
//! rules are the core's ([`timefly_core::water::bed`]).

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3, IVec2};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use timefly_core::flight::dive::downstream;
use timefly_core::region::biome::BiomeClass;
use timefly_core::region::grid::RegionSpec;
use timefly_core::terrain::LodSettings;
use timefly_core::water::Water;
use timefly_core::water::bed::{
    BedGround, BedStone, StoneSize, bed_ground, patch, stones, tiles_round,
};

use super::current::is_brisk;
use super::submerged::{SubmergedMaterial, submerged_material};
use crate::application::dive::{DiveState, WaterHere, Waters};
use crate::application::flight::FlyEye;
use crate::application::view::{BedHere, BedView, Canals, DrawnRegion};
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::sky::RegionSky;
use crate::terrain::TerrainScene;

/// The bed's make-up turns to that of the water the nymph has swum into in about this long (s).
const TURN_S: f32 = 1.5;
/// Tiles laid in one frame at most.
const TILES_PER_FRAME: usize = 6;
/// A new tile's stones rise out of the bed in this long (s).
const RISE_S: f32 = 0.6;
/// A tile's ground is read at this many points a side, and between them drawn straight.
const FLOOR_POINTS: usize = 5;
/// The share of a stone's height that is under the bed.
const SUNK: f32 = 0.25;
/// The ripples' way (radians) where no river tells it.
const STILL_RIPPLES: f32 = 0.7;

const DARK_STONE: Vec3 = Vec3::new(0.095, 0.09, 0.08);
const PALE_STONE: Vec3 = Vec3::new(0.37, 0.34, 0.285);
const RUST_STONE: Vec3 = Vec3::new(0.25, 0.155, 0.095);
const SHELL: Vec3 = Vec3::new(0.74, 0.69, 0.60);
const ALGAE: Vec3 = Vec3::new(0.075, 0.115, 0.03);
/// Algae thins out over this depth (m), as in `bed.wesl`.
const ALGAE_DEPTH_M: f64 = 7.0;

/// Whether ice has carried stones into the waters of `biome`.
fn cold(biome: BiomeClass) -> bool {
    matches!(
        biome,
        BiomeClass::Boreal | BiomeClass::Tundra | BiomeClass::IceCap | BiomeClass::Alpine
    )
}

/// How green stones grow at `p`: in fresh still water most.
fn algae(waters: &Waters, p: DVec2) -> f32 {
    match waters.kind(p) {
        _ if waters.too_salt(p) => 0.0,
        Water::Sea => 0.35,
        Water::Lake => 0.9,
        Water::Canal => 0.8,
        Water::River { .. } => 0.7,
    }
}

/// What the bed at `p` is made of.
pub(super) fn ground_round(
    waters: &Waters,
    p: DVec2,
    brisk: bool,
    sky: Option<&RegionSky>,
) -> BedGround {
    bed_ground(waters.kind(p), brisk, sky.is_some_and(|s| cold(s.biome)))
}

/// The bed at `p`, made of `ground`.
pub(super) fn bed_view(waters: &Waters, p: DVec2, ground: BedGround) -> BedView {
    BedView {
        ground,
        algae: algae(waters, p),
        ripples: downstream(p, |q| waters.river_level_m(q))
            .map_or(STILL_RIPPLES, |way| way.to_angle() as f32),
    }
}

/// Reads what the bed round the nymph is made of.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn read_bed(
    dive: Res<DiveState>,
    fly: FlyEye,
    region: Option<Res<DrawnRegion>>,
    terrain: Option<Res<TerrainScene>>,
    sky: Option<Res<RegionSky>>,
    canals: Option<Res<Canals>>,
    time: Res<Time>,
    mut bed: ResMut<BedHere>,
) {
    let place = dive.view().and(fly.spot()).zip(region);
    let Some((spot, region)) = place else {
        bed.set_if_neq(BedHere(None));
        return;
    };
    let p = DVec2::new(spot.pos_m.x, spot.pos_m.z);
    let waters = Waters::new(&region.grid, None, p).with_canals(canals.as_deref());
    let brisk = is_brisk(&waters, terrain.as_deref(), p);
    let ground = ground_round(&waters, p, brisk, sky.as_deref());
    let next = match bed.0 {
        // The ripples keep the way they had when the nymph came down.
        Some(was) => {
            let t = 1.0 - (-time.delta_secs() * 3.0 / TURN_S).exp();
            BedView {
                ground: was.ground.toward(&ground, t),
                algae: was.algae + (algae(&waters, p) - was.algae) * t,
                ripples: was.ripples,
            }
        }
        None => bed_view(&waters, p, ground),
    };
    bed.set_if_neq(BedHere(Some(next)));
}

/// A tile of stones on the bed.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct StoneTile {
    size: StoneSize,
    tile: IVec2,
    /// The region it was laid in: the nymph may travel to another year without coming up.
    spec: RegionSpec,
    /// How long it has lain there (s).
    age_s: f32,
}

/// The stones' one material, made with the first tile.
#[derive(Default)]
pub(super) struct StoneAssets(Option<Handle<SubmergedMaterial>>);

/// The bed under a tile, read at [`FLOOR_POINTS`] squared points.
pub(super) struct TileFloor {
    corner: DVec2,
    side: f64,
    /// Bed heights (m) and the level over them, `None` out of the water.
    points: Vec<Option<(f64, f64)>>,
}

impl TileFloor {
    /// The square `side` m wide from `corner` (region-local m), at the resting water level.
    pub fn read(waters: &Waters, corner: DVec2, side: f64) -> TileFloor {
        Self::read_with(waters, corner, side, |w, at| w.column(at))
    }

    /// The square `side` m wide from `corner` (region-local m), at the swash's lowest level so
    /// submerged bed growth stays underwater when waves draw back.
    pub fn read_ebbed(waters: &Waters, corner: DVec2, side: f64) -> TileFloor {
        Self::read_with(waters, corner, side, |w, at| w.ebbed(at))
    }

    fn read_with(
        waters: &Waters,
        corner: DVec2,
        side: f64,
        sample: impl Fn(&Waters, DVec2) -> Option<timefly_core::water::Column>,
    ) -> TileFloor {
        let n = FLOOR_POINTS;
        let step = side / (n - 1) as f64;
        let points = (0..n * n)
            .map(|k| {
                let at = corner + DVec2::new((k % n) as f64, (k / n) as f64) * step;
                sample(waters, at).map(|c| (c.bed_m, c.level_m))
            })
            .collect();
        TileFloor {
            corner,
            side,
            points,
        }
    }

    /// The bed's height and slope (m per m along x and z) and the level at `p` on the tile.
    pub fn at(&self, p: DVec2) -> Option<(f64, DVec2, f64)> {
        let n = FLOOR_POINTS;
        let step = self.side / (n - 1) as f64;
        let q = ((p - self.corner) / step).clamp(DVec2::ZERO, DVec2::splat((n - 1) as f64));
        let cell = q.floor().min(DVec2::splat((n - 2) as f64));
        let f = q - cell;
        let i = cell.y as usize * n + cell.x as usize;
        let [a, b, c, d] = [i, i + 1, i + n, i + n + 1].map(|k| self.points[k]);
        let ((a, level), (b, _), (c, _), (d, _)) = (a?, b?, c?, d?);
        let height = (a * (1.0 - f.x) + b * f.x) * (1.0 - f.y) + (c * (1.0 - f.x) + d * f.x) * f.y;
        let slope = DVec2::new(
            (b - a) * (1.0 - f.y) + (d - c) * f.y,
            (c - a) * (1.0 - f.x) + (d - b) * f.x,
        ) / step;
        Some((height, slope, level))
    }
}

/// `p` (region-local m) in finest cells from the region's corner, as the ground's shader counts.
pub(super) fn cells(settings: &LodSettings, p: DVec2) -> DVec2 {
    (p + settings.extent_m() / 2.0) / settings.finest_quad_m()
}

/// The stones' domes as one mesh about the middle of their tile, at `base_m`; `None` when bare.
fn stone_mesh(all: &[(BedStone, f64, DVec2, f32)], middle: DVec2, base_m: f64) -> Option<Mesh> {
    if all.is_empty() {
        return None;
    }
    let (mut positions, mut normals, mut colours) = (Vec::new(), Vec::new(), Vec::new());
    let mut indices: Vec<u32> = Vec::new();
    for (stone, floor_m, slope, green) in all {
        let sides: u32 = if stone.radius_m > 0.1 { 9 } else { 6 };
        let first = positions.len() as u32;
        let at = stone.at - middle;
        let centre = Vec3::new(at.x as f32, (floor_m - base_m) as f32, at.y as f32);
        let turn = Quat::from_rotation_arc(
            Vec3::Y,
            Vec3::new(-slope.x as f32, 1.0, -slope.y as f32).normalize(),
        ) * Quat::from_rotation_y(stone.yaw);
        let radii = Vec3::new(
            stone.radius_m * stone.stretch.sqrt(),
            stone.height_m / (1.0 - SUNK),
            stone.radius_m / stone.stretch.sqrt(),
        );
        let colour = stone_colour(stone);
        let mut vertex = |dir: Vec3| {
            let p = dir * radii - Vec3::Y * SUNK * radii.y;
            positions.push((centre + turn * p).to_array());
            normals.push((turn * (dir / radii).normalize()).to_array());
            // Algae takes the tops, and the foot is dark with silt.
            let top = dir.y.clamp(0.0, 1.0);
            let c = colour.lerp(ALGAE, 0.65 * green * top) * (0.55 + 0.45 * top.min(0.5) * 2.0);
            colours.push([c.x, c.y, c.z, 1.0]);
        };
        // Two rings and the top; no two stones quite round.
        for (ring, (y, r)) in [(0.12f32, 0.993f32), (0.68, 0.733)].into_iter().enumerate() {
            for k in 0..sides {
                let angle = (k as f32 + 0.5 * ring as f32) / sides as f32 * std::f32::consts::TAU;
                let bump = 1.0 + 0.13 * (3.0 * angle + 9.0 * stone.tone).sin();
                let (s, c) = angle.sin_cos();
                vertex(Vec3::new(c * r * bump, y, s * r * bump));
            }
        }
        vertex(Vec3::Y);
        for k in 0..sides {
            let next = (k + 1) % sides;
            let (a, b) = (first + k, first + next);
            let (c, d) = (first + sides + k, first + sides + next);
            let top = first + 2 * sides;
            indices.extend([a, c, b, b, c, d, c, top, d]);
        }
    }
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

/// A stone's own colour (linear): greys, some rusty; shells pale.
fn stone_colour(stone: &BedStone) -> Vec3 {
    if stone.shell {
        return SHELL * (0.8 + 0.2 * stone.tone);
    }
    let grey = DARK_STONE.lerp(PALE_STONE, stone.tone * stone.tone);
    let rusty = (stone.yaw * 7.3).fract();
    if rusty > 0.8 {
        grey.lerp(RUST_STONE, 0.6)
    } else {
        grey
    }
}

/// Lays the stones round the nymph, nearest first, and takes up those left behind.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn lay_stones(
    mut commands: Commands,
    dive: Res<DiveState>,
    bed: Res<BedHere>,
    fly: FlyEye,
    region: Option<Res<DrawnRegion>>,
    canals: Option<Res<Canals>>,
    time: Res<Time>,
    mut assets: Local<StoneAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SubmergedMaterial>>,
    mut laid: Query<(Entity, &mut StoneTile, &mut Transform)>,
) {
    let scene = dive.view().zip(bed.0).zip(fly.spot()).zip(region);
    let Some((((water, bed), spot), region)) = scene else {
        for (tile, ..) in &laid {
            commands.entity(tile).despawn();
        }
        return;
    };
    let eye = DVec2::new(spot.pos_m.x, spot.pos_m.z);
    let spec = region.grid.spec;
    let mut wanted: HashMap<(StoneSize, IVec2), f64> = HashMap::new();
    let waters = Waters::new(&region.grid, None, eye).with_canals(canals.as_deref());
    if in_sight_of_bed(&water, spot.pos_m.y, &waters, eye) {
        for size in StoneSize::ALL {
            for tile in tiles_round(eye, size, water.murk.sight_m) {
                let middle = (tile.as_dvec2() + 0.5) * size.tile_m();
                wanted.insert((size, tile), middle.distance(eye));
            }
        }
    }
    for (entity, mut tile, mut transform) in &mut laid {
        if tile.spec != spec || wanted.remove(&(tile.size, tile.tile)).is_none() {
            commands.entity(entity).despawn();
        } else if tile.age_s < RISE_S {
            tile.age_s += time.delta_secs();
            transform.scale.y = rise(tile.age_s);
        }
    }
    let mut missing: Vec<_> = wanted.into_iter().collect();
    missing.sort_by(|a, b| a.1.total_cmp(&b.1));
    let material = assets
        .0
        .get_or_insert_with(|| materials.add(submerged_material(0.7)));
    for ((size, tile), _) in missing.into_iter().take(TILES_PER_FRAME) {
        let floor = TileFloor::read(&waters, tile.as_dvec2() * size.tile_m(), size.tile_m());
        let middle = (tile.as_dvec2() + 0.5) * size.tile_m();
        let salty = waters.kind(middle) == Water::Sea;
        let all: Vec<_> = stones(tile, size, salty, |p| {
            let (height, slope, level) = floor.at(p)?;
            let coarse = patch(cells(&region.settings, p));
            let depth = (level - height) as f32;
            Some(bed.ground.mix(depth, slope.length() as f32, coarse))
        })
        .into_iter()
        .filter_map(|stone| {
            let (height, slope, level) = floor.at(stone.at)?;
            let green = bed.algae * (-(level - height).max(0.0) / ALGAE_DEPTH_M).exp() as f32;
            Some((stone, height, slope, green))
        })
        .collect();
        let base_m = all.first().map_or(0.0, |s| s.1);
        let mut entity = commands.spawn((
            Name::new("Stones on the bed"),
            StoneTile {
                size,
                tile,
                spec,
                age_s: 0.0,
            },
            ScatterAnchor {
                local_m: DVec3::new(middle.x, base_m, middle.y),
            },
            Transform::from_scale(Vec3::new(1.0, rise(0.0), 1.0)),
            Visibility::default(),
            RenderLayers::layer(TERRAIN_LAYER),
        ));
        if let Some(mesh) = stone_mesh(&all, middle, base_m) {
            entity.insert((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
                NotShadowCaster,
            ));
        }
    }
}

/// How far a tile's stones have risen from the bed, `age_s` after it was laid.
pub(super) fn rise(age_s: f32) -> f32 {
    let t = (age_s / RISE_S).clamp(0.02, 1.0);
    t * (2.0 - t)
}

/// Whether the nymph at height `y_m` can make out the bed at all.
pub(super) fn in_sight_of_bed(water: &WaterHere, y_m: f64, waters: &Waters, eye: DVec2) -> bool {
    waters
        .column(eye)
        .is_none_or(|c| y_m - c.bed_m < water.murk.sight_m * 1.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stone(radius_m: f32) -> BedStone {
        BedStone {
            at: DVec2::new(100.4, -31.8),
            radius_m,
            height_m: 0.6 * radius_m,
            stretch: 1.3,
            yaw: 1.0,
            tone: 0.4,
            shell: false,
        }
    }

    #[test]
    fn stones_sit_on_the_bed_and_face_out() {
        let all = [
            (stone(0.3), -4.0, DVec2::ZERO, 0.0),
            (stone(0.03), -4.1, DVec2::new(0.2, 0.0), 1.0),
        ];
        let middle = DVec2::new(100.0, -32.0);
        let mesh = stone_mesh(&all, middle, -4.0).expect("two stones");
        let read = |a| {
            mesh.attribute(a)
                .and_then(|v| v.as_float3())
                .expect("three floats")
                .iter()
                .map(|v| Vec3::from_array(*v))
                .collect::<Vec<_>>()
        };
        let points = read(Mesh::ATTRIBUTE_POSITION);
        let normals = read(Mesh::ATTRIBUTE_NORMAL);
        let top = points.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        assert!((top - 0.18).abs() < 1e-3, "{top}");
        // Every foot is in the ground.
        assert!(points[..9].iter().all(|p| p.y < 0.0));
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("no indices");
        };
        for t in indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| points[i as usize]);
            let face = (b - a).cross(c - a);
            let out: Vec3 = t.iter().map(|&i| normals[i as usize]).sum();
            assert!(face.dot(out) > 0.0, "{a} {b} {c}");
        }
        assert!(stone_mesh(&[], middle, 0.0).is_none());
    }

    #[test]
    fn a_tile_reads_its_ground_between_the_points() {
        let n = FLOOR_POINTS;
        let floor = TileFloor {
            corner: DVec2::new(6.0, -12.0),
            side: 6.0,
            // A plane rising 1 in 10 along x, under 5 m of water at its corner.
            points: (0..n * n)
                .map(|k| Some((0.15 * (k % n) as f64, 5.0)))
                .collect(),
        };
        let (height, slope, level) = floor.at(DVec2::new(9.3, -7.0)).expect("in the water");
        assert!((height - 0.33).abs() < 1e-9, "{height}");
        assert!(slope.abs_diff_eq(DVec2::new(0.1, 0.0), 1e-9), "{slope}");
        assert_eq!(level, 5.0);
        let mut dry = floor;
        dry.points[0] = None;
        assert!(dry.at(DVec2::new(6.1, -11.9)).is_none());
    }
}
