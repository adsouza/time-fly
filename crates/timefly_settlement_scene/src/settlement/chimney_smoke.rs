//! Smoke from the chimneys of the cold lands' houses ([`timefly_settlement::chimneys`]): from most
//! of them through the polar night, and by day from those that cook or keep warm by a fire.
//!
//! Like a geyser's mist, all of it is one translucent mesh of soft round puffs that face the camera,
//! rebuilt each frame. Every puff rises from its chimney, slows, spreads and leans over with the
//! prevailing wind, which the sea's waves, the falls' mist and the volcanoes' plumes follow too.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use timefly_core::region::wind::wind_axis;
use timefly_core::settlement::chimneys::Smoke;
use timefly_settlement::reach::SITE_REACH_M;
use timefly_settlement::survey::CHUNK_M;

use super::tiles::SettlementTiles;
use crate::scatter::ScatterAnchor;
use crate::scene::{PlantView, TERRAIN_LAYER};
use timefly_shell::night::{Night, night_gain};

/// How far (m) from the camera chimneys smoke, and the last stretch over which that fades.
const SMOKE_M: f64 = 420.0;
const FADE_M: f64 = 120.0;
/// At most this many smoke at once, the nearest.
const MOST: usize = if cfg!(target_arch = "wasm32") { 24 } else { 48 };
/// The chimneys are looked over again once the camera has moved this far (m).
const LOOK_AGAIN_M: f64 = 12.0;
/// A chimney's puffs in the air at once, and how long (s) each lasts.
const PUFFS: u32 = 17;
const LIFE_S: f32 = 13.0;
/// How much closer together they are at the mouth than farther up, so that they look like one plume
/// there and not like a string of balls: a power of their age.
const CLOSE: f32 = 1.7;
/// How fast (m/s) smoke leaves a chimney, how soon (s) it slows, and the breeze that takes it.
const RISE_MPS: f32 = 1.5;
const SLOWS_S: f32 = 4.5;
const BREEZE_MPS: f32 = 1.1;
/// How thick a puff is at most.
const THICK: f32 = 0.5;
/// How far smoke in the moon's light keeps the brightness it has by day: not at all at 0, all of it
/// at 1. As dark as the roofs behind it, none of it would be seen.
const MOONLIT: f32 = 0.45;

/// A smoking chimney: its mouth, and a number of its own to vary by.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Flue {
    mouth: DVec3,
    phase: f32,
}

/// The smoke near the camera.
#[derive(Default)]
pub(super) struct Drawn {
    flues: Vec<Flue>,
    /// Where the camera was when they were looked for, and the tiles' revision and the night then.
    looked: Option<(DVec3, u64, bool)>,
    entity: Option<(Entity, Handle<Mesh>)>,
}

/// A puff of `phase` at `age` (0 to 1 of its life) from its chimney's mouth: the way from there (m),
/// how wide it is (m) and how thick (0 to 1).
fn puff(age: f32, phase: f32, wind: Vec2) -> (Vec3, f32, f32) {
    let t = age * LIFE_S;
    // It is slowed by the air it stirs, while the wind takes hold of it.
    let slowed = SLOWS_S * (1.0 - (-t / SLOWS_S).exp());
    let (up, away) = (RISE_MPS * slowed, BREEZE_MPS * (t - slowed));
    let sway = 0.35 * age.sqrt() * (phase * 61.0 + t * 0.7).sin();
    let along = wind * away + wind.perp() * sway;
    let size = 0.26 + 1.7 * age.powf(0.8);
    let thick = (age * 12.0).min(1.0) * (1.0 - age).powf(1.3);
    (Vec3::new(along.x, up, along.y), size, thick)
}

fn collect_tile_flues(
    tile: &super::tiles::ShownTile,
    eye: DVec3,
    night: f32,
    near: &mut Vec<(f64, Flue)>,
) {
    let mut add = |mouth: DVec3, smoke: Smoke| {
        let d = mouth.distance(eye);
        if d < SMOKE_M && smoke.rises(night) {
            let phase = (mouth.x * 0.317 + mouth.z * 0.713).rem_euclid(1.0) as f32;
            near.push((d, Flue { mouth, phase }));
        }
    };
    for (mouth, smoke) in (tile.layout.buildings.iter()).filter_map(|b| b.chimney_mouth()) {
        add(mouth, smoke);
    }
    for (&(x, z), chunk) in tile.layout.survey.chunks.iter() {
        let middle = (DVec2::new(f64::from(x), f64::from(z)) + 0.5) * CHUNK_M;
        if (middle - eye.xz()).abs().max_element() > SMOKE_M + CHUNK_M {
            continue;
        }
        for (mouth, smoke) in chunk.buildings.iter().filter_map(|s| s.chimney_mouth()) {
            add(mouth, smoke);
        }
    }
}

/// The nearest smoking chimneys round `eye`.
fn flues(tiles: &SettlementTiles, eye: DVec3, night: f32) -> Vec<Flue> {
    let mut near: Vec<(f64, Flue)> = Vec::new();
    for (key, tile) in &tiles.shown {
        if key.distance_m(eye.xz()) > SMOKE_M + SITE_REACH_M {
            continue;
        }
        collect_tile_flues(tile, eye, night, &mut near);
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(MOST);
    near.into_iter().map(|(_, flue)| flue).collect()
}

/// The puffs of `flues` at `now` (s) as one mesh about `eye`, far ones first, each a fan that
/// faces the camera, thins to nothing at its rim and is `bright` times as bright as by day.
fn smoke_mesh(
    flues: &[Flue],
    (eye, camera): (DVec3, Quat),
    wind: Vec2,
    now: f32,
    bright: f32,
) -> Mesh {
    /// The corners of a puff's rim.
    const RIM: u32 = 8;
    let mut puffs: Vec<(f32, Vec3, f32, f32)> = Vec::with_capacity(flues.len() * PUFFS as usize);
    for flue in flues {
        let from = (flue.mouth - eye).as_vec3();
        let far = f64::from(from.length());
        let fade = ((SMOKE_M - far) / FADE_M).clamp(0.0, 1.0) as f32;
        for k in 0..PUFFS {
            let turn = now / LIFE_S + flue.phase + k as f32 / PUFFS as f32;
            // Each puff that leaves is a little different from the last.
            let own = (flue.phase + 0.618 * (turn.floor() + k as f32)).fract();
            let (at, size, thick) = puff(turn.fract().powf(CLOSE), own, wind);
            let at = from + at;
            let size = size * (0.8 + 0.4 * own);
            puffs.push((at.length(), at, size, THICK * thick * fade));
        }
    }
    puffs.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (right, up) = (camera * Vec3::X, camera * Vec3::Y);
    let rim: Vec<Vec3> = (0..RIM)
        .map(|k| {
            let (s, c) = (k as f32 / RIM as f32 * std::f32::consts::TAU).sin_cos();
            right * c + up * s
        })
        .collect();
    let mut positions = Vec::with_capacity(puffs.len() * 9);
    let mut colours = Vec::with_capacity(puffs.len() * 9);
    let mut indices = Vec::with_capacity(puffs.len() * 24);
    for (_, at, size, thick) in puffs {
        let base = positions.len() as u32;
        // Wood smoke: a pale blue grey.
        let colour = |a: f32| [0.62 * bright, 0.66 * bright, 0.71 * bright, a];
        positions.push(at.to_array());
        colours.push(colour(thick));
        for (k, way) in rim.iter().enumerate() {
            positions.push((at + *way * size).to_array());
            colours.push(colour(0.0));
            let k = k as u32;
            indices.extend([base, base + 1 + k, base + 1 + (k + 1) % RIM]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices))
}

/// Draws the smoke round the camera.
pub(super) fn draw(
    mut commands: Commands,
    (tiles, view, night): (
        Res<SettlementTiles>,
        Option<Res<PlantView>>,
        Option<Res<Night>>,
    ),
    cameras: Query<(&GlobalTransform, &RenderLayers), With<Camera3d>>,
    time: Res<Time<Virtual>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut drawn: Local<Drawn>,
) {
    let drawn = &mut *drawn;
    let eye = view.as_ref().map(|v| v.camera_local_m);
    let night = night.map_or(0.0, |n| n.0);
    if let Some(eye) = eye {
        let dark = Smoke::InWinter.rises(night);
        let seen = (tiles.shown_revision, dark);
        let again = (drawn.looked)
            .is_none_or(|(at, r, n)| at.distance(eye) > LOOK_AGAIN_M || (r, n) != seen);
        if again {
            drawn.looked = Some((eye, seen.0, seen.1));
            drawn.flues = flues(&tiles, eye, night);
        }
    } else {
        *drawn = Drawn {
            entity: drawn.entity.take(),
            ..default()
        };
    }
    let camera = (cameras.iter())
        .find(|(_, layers)| layers.intersects(&RenderLayers::layer(TERRAIN_LAYER)))
        .map(|(at, _)| at.rotation());
    let (Some(view), Some(eye), Some(camera), false) = (view, eye, camera, drawn.flues.is_empty())
    else {
        if let Some((entity, _)) = drawn.entity.take() {
            commands.entity(entity).try_despawn();
        }
        return;
    };
    let wind = wind_axis(&view.grid.spec.frame()).0.as_vec2();
    let bright = night_gain(night).powf(MOONLIT);
    let now = time.elapsed_secs_wrapped();
    let mesh = smoke_mesh(&drawn.flues, (eye, camera), wind, now, bright);
    if let Some((entity, handle)) = &drawn.entity {
        if let Some(mut current) = meshes.get_mut(handle) {
            *current = mesh;
        }
        commands
            .entity(*entity)
            .try_insert(ScatterAnchor { local_m: eye });
        return;
    }
    let handle = meshes.add(mesh);
    let entity = commands.spawn((
        Name::new("Chimney smoke"),
        ScatterAnchor { local_m: eye },
        Transform::default(),
        Mesh3d(handle.clone()),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })),
        NoFrustumCulling,
        NotShadowCaster,
        RenderLayers::layer(TERRAIN_LAYER),
    ));
    drawn.entity = Some((entity.id(), handle));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_puff_rises_spreads_and_goes_with_the_wind() {
        let at = |age| puff(age, 0.3, Vec2::X);
        let (start, _, unseen) = at(0.0);
        assert_eq!((start, unseen), (Vec3::ZERO, 0.0));
        let (young, narrow, thick) = at(0.1);
        let (old, wide, thin) = at(0.9);
        assert!(
            young.y > 1.0 && young.y < old.y && old.y < 12.0,
            "{young} {old}"
        );
        assert!(young.x < 0.5 && old.x > 4.0, "{young} {old}");
        assert!(narrow < 0.6 && wide > 1.2 && thin < 0.1 && thick > 0.5);
    }

    #[test]
    fn the_smoke_is_one_mesh_that_faces_the_camera() {
        let flue = |x: f64, phase| Flue {
            mouth: DVec3::new(x, 9.0, -30.0),
            phase,
        };
        let flues = [flue(0.0, 0.2), flue(400.0, 0.7)];
        let mesh = smoke_mesh(&flues, (DVec3::ZERO, Quat::IDENTITY), Vec2::X, 100.0, 1.0);
        assert_eq!(mesh.count_vertices(), 2 * 9 * PUFFS as usize);
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let at = at.as_float3().unwrap();
        for fan in at.chunks(9) {
            assert!(fan.iter().all(|p| (p[2] - fan[0][2]).abs() < 1e-3));
        }
        // The farther chimney's come first, to be drawn under the nearer's.
        assert!(at[0][0] > 300.0 && at[at.len() - 1][0] < 20.0);
    }

    fn placed_with_chimney(
        x: f64,
        z: f64,
        smoke: Smoke,
    ) -> timefly_settlement::tile_types::PlacedBuilding {
        use timefly_core::settlement::KitId;
        use timefly_core::settlement::layout::OrientedRect;
        use timefly_core::settlement::model::{Building, FormId, MaterialId};
        use timefly_settlement::tile_types::{
            Band, Chimney, Masonry, PlacedBuilding, PlatformFace,
        };
        PlacedBuilding {
            building: Building {
                footprint: OrientedRect {
                    centre: [x, z],
                    half: [3.0, 3.0],
                    yaw: 0.0,
                },
                height_m: 8.0,
                form: FormId(0),
                material: MaterialId(0),
            },
            ground_m: 0.0,
            seed: 0,
            kit: KitId(0),
            mesh: 0,
            platform_base_m: None,
            platform: PlatformFace::Walls,
            temperate: false,
            band: Band::Any,
            block_offset: [0.0; 3],
            chimney: Some(Chimney {
                foot: [0.0, 8.0, 0.0],
                half: [0.3, 0.3],
                height_m: 2.0,
                masonry: Masonry::Brick,
                drawn: true,
                smoke,
            }),
        }
    }

    #[test]
    fn flues_and_draw_collect_update_and_despawn_smoke() {
        use crate::settlement::scene_tests::{region, shown_tile};
        use bevy::asset::AssetPlugin;
        use timefly_core::terrain::LodSettings;
        use timefly_settlement::chimneys::{Chimney, Mapped, Masonry};
        use timefly_settlement::survey::{Chunk, Solid};
        use timefly_settlement::tiles::{SettlementTileKey, TileLayout};

        let mut tiles = SettlementTiles::default();
        let near_key = SettlementTileKey::containing(DVec2::ZERO);
        let far_key = SettlementTileKey::containing(DVec2::new(50_000.0, 0.0));
        let mut near_layout = TileLayout::default();
        near_layout
            .buildings
            .push(placed_with_chimney(5.0, 5.0, Smoke::Always));
        near_layout
            .buildings
            .push(placed_with_chimney(8.0, 5.0, Smoke::InWinter));
        near_layout
            .buildings
            .push(placed_with_chimney(SMOKE_M + 500.0, 0.0, Smoke::Always));
        let mut near_chunk = Chunk::default();
        near_chunk.buildings.push(
            Solid::block_of(
                [
                    DVec2::new(10.0, 10.0),
                    DVec2::new(10.0, 16.0),
                    DVec2::new(16.0, 16.0),
                    DVec2::new(16.0, 10.0),
                ],
                0.0,
                10.0,
                1,
            )
            .with_chimney(Mapped {
                at: DVec2::new(12.0, 12.0),
                yaw: 0.0,
                chimney: Chimney {
                    foot: [0.0, 10.0, 0.0],
                    half: [0.3, 0.3],
                    height_m: 2.0,
                    masonry: Masonry::Brick,
                    drawn: true,
                    smoke: Smoke::Always,
                },
            }),
        );
        let chunks = std::sync::Arc::make_mut(&mut near_layout.survey.chunks);
        chunks.insert((0, 0), near_chunk);
        chunks.insert((500, 500), Chunk::default());

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<Night>()
            .add_systems(Update, draw);
        let near_e = app.world_mut().spawn_empty().id();
        let far_e = app.world_mut().spawn_empty().id();
        tiles
            .shown
            .insert(near_key, shown_tile(near_key, near_e, near_layout));
        tiles
            .shown
            .insert(far_key, shown_tile(far_key, far_e, TileLayout::default()));

        let day = flues(&tiles, DVec3::ZERO, 0.0);
        let night = flues(&tiles, DVec3::ZERO, 1.0);
        assert!(night.len() > day.len());

        // Missing PlantView -> nothing spawned.
        app.insert_resource(tiles);
        app.update();
        let count_smoke = |world: &mut World| {
            world
                .query::<&Name>()
                .iter(world)
                .filter(|n| n.as_str() == "Chimney smoke")
                .count()
        };
        assert_eq!(count_smoke(app.world_mut()), 0);

        let grid = region(40.76, -73.99, 2026, |_, _| 0.0);
        app.world_mut().spawn((
            Camera3d::default(),
            GlobalTransform::IDENTITY,
            RenderLayers::layer(TERRAIN_LAYER),
        ));
        app.insert_resource(PlantView {
            grid: grid.clone(),
            camera_local_m: DVec3::ZERO,
            heading: DVec2::NEG_Y,
            settings: LodSettings::region(),
        });
        app.update();
        assert_eq!(count_smoke(app.world_mut()), 1);

        // Repeat tick updates mesh in place without spawning a second entity.
        app.update();
        assert_eq!(count_smoke(app.world_mut()), 1);

        // Moving > LOOK_AGAIN_M re-runs flues and still keeps one smoke entity (or despawns when empty).
        app.insert_resource(PlantView {
            grid,
            camera_local_m: DVec3::new(LOOK_AGAIN_M + 20.0, 0.0, 0.0),
            heading: DVec2::NEG_Y,
            settings: LodSettings::region(),
        });
        app.update();
        assert_eq!(count_smoke(app.world_mut()), 1);

        app.world_mut().remove_resource::<PlantView>();
        app.update();
        assert_eq!(count_smoke(app.world_mut()), 0);
    }
}
