//! Draws Times Square's billboards ([`timefly_settlement::billboards`]) with the sheet of ads:
//! the screens among them each go on to another ad every few seconds.

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::Affine2;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use timefly_settlement::billboards::{Billboard, DEEP_M, RIM_M};
use timefly_wording::ads::{self, City, SHEET};

use super::super::SettlementTiles;
use crate::scene::{AdSheet, TERRAIN_LAYER};
use crate::terrain::TerrainScene;

/// How long (s) a screen shows one ad, and how many sets of screens change at their own times.
const SHOWN_S: f32 = 8.0;
const SETS: usize = 4;
/// How far (m) a sign's face stands off its case.
const OFF_M: f32 = 0.03;

#[derive(Default)]
pub(in crate::settlement) struct Drawn {
    /// By the tile they hang in.
    signs: HashMap<Entity, Vec<Entity>>,
    case: Option<Handle<StandardMaterial>>,
    screens: Vec<Handle<StandardMaterial>>,
    /// The step of each set of screens.
    steps: [u32; SETS],
}

/// How far through its ads a set of screens is after `s` seconds.
fn step(set: usize, s: f32) -> u32 {
    ((s + SHOWN_S * set as f32 / SETS as f32) / SHOWN_S) as u32
}

/// The way over the sheet from each ad to the one that is shown `step` ads later.
fn onward(step: u32) -> Affine2 {
    let [x, y] = ads::origin(step as usize % ads::PLACES);
    let sheet = SHEET.map(|n| n as f32);
    Affine2::from_translation(Vec2::new(x as f32 / sheet[0], y as f32 / sheet[1]))
}

/// The meshes that a tile's signs are drawn as: their cases, the faces of those that stay as they
/// are, and each set of screens.
const PARTS: usize = SETS + 2;

fn build<'a>(signs: impl Iterator<Item = &'a Billboard>, origin: Vec2) -> [Option<Mesh>; PARTS] {
    let mut built = [const { None::<Mesh> }; PARTS];
    let mut add = |to: usize, mesh: Mesh| match &mut built[to] {
        Some(all) => all.merge(&mesh).expect("the same attributes"),
        none => *none = Some(mesh),
    };
    for sign in signs {
        let out = sign.out.as_vec2();
        let turn = Quat::from_rotation_y(out.x.atan2(out.y));
        let back = sign.at.as_vec3() - Vec3::new(origin.x, 0.0, origin.y);
        let place =
            |off: f32| Transform::from_translation(back + turn * Vec3::Z * off).with_rotation(turn);
        let (wide, high) = (sign.wide_m, sign.high_m());
        let case = Mesh::from(Cuboid::new(wide + 2.0 * RIM_M, high + 2.0 * RIM_M, DEEP_M));
        add(0, case.transformed_by(place(DEEP_M / 2.0)));
        let mut face = Mesh::from(Rectangle::new(wide, high));
        let [[left, top], [right, bottom]] = ads::uv(sign.place.into());
        let corners = [[right, top], [left, top], [left, bottom], [right, bottom]];
        face.insert_attribute(Mesh::ATTRIBUTE_UV_0, corners.to_vec());
        let part = if sign.screen {
            2 + usize::from(sign.place) * 5 / 3 % SETS
        } else {
            1
        };
        add(part, face.transformed_by(place(DEEP_M + OFF_M)));
    }
    built
}

fn spawn_tile_signs(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    tile: Entity,
    key: timefly_settlement::tiles::SettlementTileKey,
    signs: &[Billboard],
    (case, printed, screens): (
        &Handle<StandardMaterial>,
        &Handle<StandardMaterial>,
        &[Handle<StandardMaterial>],
    ),
) -> Vec<Entity> {
    let [x, z] = key.rect().min_m.map(|v| v as f32);
    let mut parts = Vec::new();
    for (i, mesh) in build(signs.iter(), Vec2::new(x, z)).into_iter().enumerate() {
        let Some(mesh) = mesh else {
            continue;
        };
        let material = match i {
            0 => case,
            1 => printed,
            _ => &screens[i - 2],
        };
        let part = commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            RenderLayers::layer(TERRAIN_LAYER),
            NotShadowCaster,
            ChildOf(tile),
        ));
        parts.push(part.id());
    }
    parts
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(in crate::settlement) fn draw(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    terrain: Option<Res<TerrainScene>>,
    sheet: Option<ResMut<AdSheet>>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut drawn: Local<Drawn>,
) {
    let (Some(terrain), Some(mut sheet)) = (terrain, sheet) else {
        drawn.signs.clear();
        return;
    };
    let year = terrain.grid.spec.snapshot.year();
    let hung: HashMap<_, _> = tiles
        .shown()
        .filter(|(_, tile)| !tile.layout.billboards.is_empty())
        .map(|(key, tile)| (tile.entity, (key, &tile.layout.billboards)))
        .collect();
    drawn.signs.retain(|tile, parts| {
        let keep = hung.contains_key(tile);
        for part in parts.iter().filter(|_| !keep) {
            commands.entity(*part).try_despawn();
        }
        keep
    });
    if hung.is_empty() {
        return;
    }
    if sheet.wanted().is_none() {
        sheet.ask(year, City::NewYork);
    }
    let printed = sheet.bypass_change_detection().material(&mut materials);
    if drawn.screens.is_empty() {
        let screen = StandardMaterial {
            unlit: true,
            ..default()
        };
        drawn.screens = (0..SETS).map(|_| materials.add(screen.clone())).collect();
    }
    change(&mut drawn, &printed, &mut materials, time.elapsed_secs());
    let case = drawn.case.get_or_insert_with(|| {
        let dark = crate::landmarks::material([38, 40, 44]);
        materials.add(dark)
    });
    let case = case.clone();
    for (tile, (key, signs)) in hung {
        if drawn.signs.contains_key(&tile) {
            continue;
        }
        let parts = spawn_tile_signs(
            &mut commands,
            &mut meshes,
            tile,
            *key,
            signs,
            (&case, &printed, &drawn.screens),
        );
        drawn.signs.insert(tile, parts);
    }
}

/// Moves each set of screens on to its next ad when it is time, and gives them the sheet as
/// soon as it is printed.
fn change(
    drawn: &mut Drawn,
    printed: &Handle<StandardMaterial>,
    materials: &mut Assets<StandardMaterial>,
    s: f32,
) {
    let texture = materials
        .get(printed)
        .and_then(|m| m.base_color_texture.clone());
    for (set, screen) in drawn.screens.iter().enumerate() {
        let now = step(set, s);
        let old = materials.get(screen).map(|m| &m.base_color_texture);
        if drawn.steps[set] == now && old == Some(&texture) {
            continue;
        }
        drawn.steps[set] = now;
        if let Some(mut material) = materials.get_mut(screen) {
            material.base_color_texture = texture.clone();
            material.uv_transform = onward(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::{DVec2, DVec3};
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn a_sign_faces_away_from_its_wall_and_reads_from_left_to_right() {
        let sign = Billboard {
            at: DVec3::new(5.0, 20.0, 5.0),
            out: DVec2::X,
            wide_m: 8.0,
            place: 0,
            screen: false,
        };
        let faces = build([sign].iter(), Vec2::ZERO);
        let face = faces[1..].iter().flatten().next().expect("a face");
        let points = face.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let points = points.as_float3().unwrap();
        let Some(VertexAttributeValues::Float32x2(uvs)) = face.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("no texture coordinates");
        };
        let [[left, top], _] = ads::uv(0);
        let first = uvs.iter().position(|uv| *uv == [left, top]).unwrap();
        // Seen from the east, north is on the right hand.
        let [x, y, z] = points[first];
        assert!(x > 5.0 + DEEP_M && y == 22.0 && z == 9.0, "{x} {y} {z}");
        let normals = face.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
        assert!(normals.as_float3().unwrap()[0][0] > 0.99);
    }

    #[test]
    fn the_screens_show_every_ad_in_turn_but_never_all_change_at_once() {
        let steps = |s: f32| [0, 1, 2, 3].map(|set| step(set, s));
        let mut last = steps(0.0);
        for tick in 1..1_000 {
            let now = steps(tick as f32 * 0.1);
            let changed = (0..SETS).filter(|&i| now[i] != last[i]).count();
            assert!(changed <= 1);
            last = now;
        }
        let mut seen: Vec<_> = (0..24)
            .map(|k| {
                onward(k)
                    .translation
                    .to_array()
                    .map(|v| (v * 48.0).round() as i32)
            })
            .collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), ads::PLACES);
    }

    #[test]
    fn draw_spawns_updates_and_despawns_billboards() {
        use crate::settlement::scene_tests::{region, scene_app, shown_tile};
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        use timefly_settlement::tiles::{SettlementTileKey, TileLayout};

        let grid = region(40.76, -73.99, 2026, |_, _| 10.0);
        let mut app = scene_app(&grid);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)))
            .init_resource::<SettlementTiles>()
            .add_systems(Update, draw);

        // Missing AdSheet -> early return.
        app.update();

        // Empty SettlementTiles -> hung.is_empty() return.
        app.insert_resource(AdSheet::default());
        app.update();
        assert!(app.world().resource::<AdSheet>().wanted().is_none());

        let key = SettlementTileKey::containing(DVec2::ZERO);
        let layout = TileLayout {
            billboards: vec![
                Billboard {
                    at: DVec3::new(10.0, 15.0, 10.0),
                    out: DVec2::X,
                    wide_m: 8.0,
                    place: 0,
                    screen: false,
                },
                Billboard {
                    at: DVec3::new(20.0, 15.0, 10.0),
                    out: DVec2::Y,
                    wide_m: 10.0,
                    place: 1,
                    screen: true,
                },
            ],
            ..Default::default()
        };
        let tile = app.world_mut().spawn_empty().id();
        app.world_mut()
            .resource_mut::<SettlementTiles>()
            .shown
            .insert(key, shown_tile(key, tile, layout));
        app.update();
        assert_eq!(
            app.world().resource::<AdSheet>().wanted(),
            Some((timefly_core::deep_time::CalendarYear(2026), City::NewYork))
        );
        let spawned_before = app.world().get::<Children>(tile).unwrap().len();
        assert!(spawned_before >= 2);

        // Repeat tick hits contains_key skip and steps screens.
        app.update();
        assert_eq!(
            app.world().get::<Children>(tile).unwrap().len(),
            spawned_before
        );

        // Removing tile despawns its billboard parts.
        app.world_mut()
            .resource_mut::<SettlementTiles>()
            .shown
            .remove(&key);
        app.update();
        assert!(
            app.world()
                .get::<Children>(tile)
                .is_none_or(|c| c.is_empty())
        );
    }
}
