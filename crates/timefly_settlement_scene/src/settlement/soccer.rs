//! Soccer goals and penalty-kick practice on soccer fields near the camera
//! ([`timefly_settlement::soccer`]): every soccer field gets both goals, and qualifying ones get a
//! goalkeeper, a kicker, a defensive wall and the ball.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_core::terrain::drawn_ground_m;
use timefly_people::Skins;
use timefly_settlement::soccer::kit::{Key, soccer_ball};
use timefly_settlement::soccer::{Noise, Pitch, Practice, Shape, goal};
use timefly_shell::audio::{Cue, SoundAt, Voice, play_at};
use timefly_shell::render_origin::RenderOrigin;

use super::courts::Stands;
use super::players::{self, Body, COME_M, Drawn as Someone, GO_M, skins_at};
use super::tiles::SettlementTiles;
use crate::scene::PlantView;

/// Within how far (m) of the camera a field's goals stand, past how far they are gone, and the
/// most that are put up in a frame.
const STANDS_M: f64 = 500.0;
const KEEP_M: f64 = 560.0;
const NEW_A_FRAME: usize = 2;
/// From this far (m) on a soccer ball is drawn larger, up to `BALL_MOST_SOCCER`.
const BALL_FROM_M: f32 = 35.0;
const BALL_MOST_SOCCER: f32 = 1.8;

/// A soccer field near the camera, on an entity at the centre of its practiced goal line.
#[derive(Component)]
pub(super) struct Field {
    pitch: Pitch,
    /// Middle of the practiced area in the region (between the goal line and penalty spot).
    practice_centre: DVec2,
    practice: Option<Practice>,
    drawn: Option<Drawn>,
}

struct Drawn {
    root: Entity,
    ball: Entity,
    plane: Plane,
    players: Vec<Player>,
}

struct Player {
    own: Entity,
    body: Someone,
}

/// Linear ground plane (m relative to the practiced goal line centre) in the pitch frame.
#[derive(Clone, Copy)]
struct Plane {
    sx: f32,
    sz: f32,
}

impl Plane {
    fn of(view: &PlantView, pitch: &Pitch) -> Plane {
        let spot_x = pitch.spot_m().max(1.0);
        let hw = pitch.goal_size().0.max(1.0);
        Plane {
            sx: ground(view, pitch, Vec2::new(spot_x, 0.0)) / spot_x,
            sz: ground(view, pitch, Vec2::new(0.0, hw)) / hw,
        }
    }

    fn at(self, p: Vec2) -> f32 {
        self.sx * p.x + self.sz * p.y
    }
}

fn ground(view: &PlantView, pitch: &Pitch, p: Vec2) -> f32 {
    let at = |p: DVec2| drawn_ground_m(&view.grid, &view.settings, p.x, p.y, 0);
    at(pitch.in_region(p)) - at(pitch.goal)
}

/// The fields that have their goals, by tile and number, and their shared materials.
#[derive(Default)]
pub(super) struct Goals {
    built: HashMap<(Entity, usize), Entity>,
    stands: Stands,
}

/// Puts up the goals on soccer fields near the camera, and takes down those it leaves.
pub(super) fn draw(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut goals: Local<Goals>,
) {
    let Some(view) = view else {
        return;
    };
    let Goals { built, stands } = &mut *goals;
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut wanted = HashSet::new();
    let mut new = Vec::new();
    for (key, tile) in tiles.shown().filter(|t| t.0.distance_m(eye) < KEEP_M) {
        for (k, pitch) in tile.layout.pitches.iter().enumerate() {
            let far = pitch.centre().distance(eye);
            let id = (tile.entity, k);
            if built.contains_key(&id) && far < KEEP_M {
                wanted.insert(id);
            } else if far < STANDS_M && new.len() < NEW_A_FRAME {
                new.push((id, DVec2::from(key.rect().min_m), *pitch));
            }
        }
    }
    built.retain(|id, entity| {
        let keep = wanted.contains(id);
        if !keep {
            commands.entity(*entity).try_despawn();
        }
        keep
    });
    for (id, anchor, pitch) in new {
        let at = (pitch.goal - anchor).as_vec2();
        let [x, z] = pitch.goal.to_array();
        let high = drawn_ground_m(&view.grid, &view.settings, x, z, 0);
        let practice_centre = pitch.in_region(Vec2::new(0.5 * pitch.spot_m(), 0.0));
        let field = Field {
            practice: pitch.practice(),
            practice_centre,
            pitch,
            drawn: None,
        };
        let place =
            Transform::from_xyz(at.x, high, at.y).with_rotation(Quat::from_rotation_y(pitch.yaw));
        let entity = commands
            .spawn((field, place, Visibility::Inherited, ChildOf(id.0)))
            .id();
        let parts = goal::model(&pitch, |p| ground(&view, &pitch, p));
        let stores = (&mut *meshes, &mut *materials, &mut *images);
        stands.put(&mut commands, stores, entity, parts);
        built.insert(id, entity);
    }
}

/// The meshes of the players who have been seen, and the soccer ball's.
#[derive(Default)]
pub(super) struct Kit {
    players: HashMap<(Key, Skins), Arc<Shape<Handle<Mesh>>>>,
    ball: Option<Handle<Mesh>>,
}

/// Puts the players on the pitches the camera comes near, and takes them off those it leaves.
pub(super) fn come_and_go(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut fields: Query<(Entity, &mut Field)>,
    mut kit: Local<Kit>,
) {
    let Some(view) = view else {
        return;
    };
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut new = 0;
    for (entity, mut field) in &mut fields {
        let field = field.bypass_change_detection();
        let far = field.practice_centre.distance(eye);
        match (&field.drawn, &field.practice) {
            (Some(drawn), _) if far > GO_M => {
                commands.entity(drawn.root).try_despawn();
                field.drawn = None;
            }
            (None, Some(practice)) if far < COME_M && new == 0 => {
                new += 1;
                let plane = Plane::of(&view, &field.pitch);
                let skins = skins_at(field.practice_centre, &view.grid);
                let stores = (&mut commands, &mut *meshes, &mut *kit);
                field.drawn = Some(put_on(stores, entity, (practice, skins), plane));
            }
            _ => {}
        }
    }
}

fn put_on(
    (commands, meshes, kit): (&mut Commands, &mut Assets<Mesh>, &mut Kit),
    field: Entity,
    (practice, skins): (&Practice, Skins),
    plane: Plane,
) -> Drawn {
    let root = commands
        .spawn((Transform::default(), Visibility::Inherited, ChildOf(field)))
        .id();
    let ball = kit.ball.get_or_insert_with(|| meshes.add(soccer_ball()));
    let ball_pos = practice.ball(0.0);
    let ball = commands
        .spawn((
            Mesh3d(ball.clone()),
            players::drawn(),
            Transform::from_translation(
                ball_pos + Vec3::Y * plane.at(Vec2::new(ball_pos.x, ball_pos.z)),
            ),
            ChildOf(root),
        ))
        .id();
    let sees = practice.sees(0.0);
    let players = practice
        .players
        .iter()
        .enumerate()
        .map(|(k, player)| {
            let shape = kit
                .players
                .entry((player.who.key(), skins))
                .or_insert_with(|| {
                    let shape = player.who.shape(skins);
                    Arc::new(shape.map(|mesh| meshes.add(mesh)))
                });
            let spot = practice.spot(k, 0.0);
            let own = commands
                .spawn((
                    Transform::from_xyz(0.0, plane.at(spot), 0.0),
                    Visibility::Inherited,
                    ChildOf(root),
                ))
                .id();
            let pose = practice.pose(k, 0.0, sees);
            let body = Body {
                trunk: &shape.trunk,
                arms: &shape.arms,
                legs: &shape.legs,
                shoe: &shape.shoe,
                head: shape.head,
            };
            Player {
                own,
                body: body.put_on(commands, own, &pose),
            }
        })
        .collect();
    Drawn {
        root,
        ball,
        plane,
        players,
    }
}

/// Moves everyone in a penalty-kick practice, and the soccer balls.
pub(super) fn play(
    time: Res<Time<Virtual>>,
    view: Option<Res<PlantView>>,
    fields: Query<&Field>,
    mut places: Query<&mut Transform>,
) {
    let t = time.elapsed_secs();
    let eye = view.map(|v| DVec2::new(v.camera_local_m.x, v.camera_local_m.z));
    for field in &fields {
        let (Some(practice), Some(drawn)) = (&field.practice, &field.drawn) else {
            continue;
        };
        let sees = practice.sees(t);
        let mut put = |one: Entity, to: Transform| {
            if let Ok(mut place) = places.get_mut(one) {
                *place = to;
            }
        };
        let mut poses = Vec::with_capacity(drawn.players.len());
        for (k, player) in drawn.players.iter().enumerate() {
            let spot = practice.spot(k, t);
            put(
                player.own,
                Transform::from_xyz(0.0, drawn.plane.at(spot), 0.0),
            );
            poses.push(practice.pose(k, t, sees));
        }
        let far = eye.map_or(0.0, |e| e.distance(field.practice_centre)) as f32;
        let ball = practice.ball(t);
        let ball = ball + Vec3::Y * drawn.plane.at(Vec2::new(ball.x, ball.z));
        let scale = Vec3::splat((far / BALL_FROM_M).clamp(1.0, BALL_MOST_SOCCER));
        put(
            drawn.ball,
            Transform::from_translation(ball)
                .with_rotation(practice.ball_spin(t))
                .with_scale(scale),
        );
        for (player, pose) in drawn.players.iter().zip(&poses) {
            player.body.pose(pose, &mut places);
        }
    }
}

/// Makes the noise of kicks and catches, also behind the eye.
pub(super) fn sound(
    mut commands: Commands,
    time: Res<Time<Virtual>>,
    origin: Option<Res<RenderOrigin>>,
    fields: Query<&Field>,
    places: Query<(&GlobalTransform, &InheritedVisibility)>,
) {
    let (now, step) = (time.elapsed_secs(), time.delta_secs());
    let origin = origin.as_deref().copied().unwrap_or_default();
    for field in &fields {
        let (Some(practice), Some(drawn)) = (&field.practice, &field.drawn) else {
            continue;
        };
        let Some((noise, at)) = practice.noise(now - step, now) else {
            continue;
        };
        let Ok((root, there)) = places.get(drawn.root) else {
            continue;
        };
        if !there.get() {
            continue;
        }
        let voice = match noise {
            Noise::Kick => Voice::pitched(Cue::GlovePop, 0.55).at(-2.0),
            Noise::Catch => Voice::pitched(Cue::GloveCatch, 0.80).at(-5.0),
            Noise::Receive => Voice::pitched(Cue::GloveCatch, 0.95).at(-12.0),
        };
        let at_m = origin.to_local(root.transform_point(at));
        play_at(&mut commands, SoundAt { voice, at_m });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    use bevy::asset::AssetPlugin;
    use bevy::camera::visibility::VisibilityPlugin;
    use bevy::math::DVec3;
    use bevy::time::TimeUpdateStrategy;
    use timefly_core::terrain::LodSettings;
    use timefly_settlement::soccer::KEEPER;
    use timefly_settlement::tiles::{SettlementTileKey, TileLayout};

    use crate::settlement::scene_tests::{region, shown_tile};

    /// Two full-size soccer pitches: one with a practice drill and one without.
    fn fields() -> [Pitch; 2] {
        let all = (0..60).map(|k| Pitch {
            goal: DVec2::new(300.0 + 4.0 * f64::from(k), 200.0),
            yaw: 0.4,
            length_m: 100.0,
            width_m: 64.0,
            scale: 1.0,
            small: false,
        });
        let (played, empty): (Vec<_>, Vec<_>) = all.partition(|p| p.practice().is_some());
        [played[0], empty[0]]
    }

    fn park(east: f64) -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            TransformPlugin,
            VisibilityPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
        .add_message::<SoundAt>()
        .init_resource::<SettlementTiles>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .add_systems(Update, (draw, come_and_go, play, sound).chain());
        look_from(&mut app, east);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let entity = app
            .world_mut()
            .spawn((Transform::default(), Visibility::Inherited))
            .id();
        let layout = TileLayout {
            pitches: fields().to_vec(),
            ..default()
        };
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.insert(key, shown_tile(key, entity, layout));
        app
    }

    fn look_from(app: &mut App, east: f64) {
        let centre = fields()[0].centre();
        app.insert_resource(PlantView {
            grid: region(40.7, -74.0, 2026, |x, _| 50.0 - 0.02 * x as f32),
            settings: LodSettings::region(),
            camera_local_m: DVec3::new(centre.x + east, 60.0, centre.y),
            heading: DVec2::X,
        });
    }

    fn there(app: &mut App) -> (usize, usize) {
        let world = app.world_mut();
        let mut fields = world.query::<&Field>();
        fields.iter(world).fold((0, 0), |(n, people), f| {
            let drawn = f.drawn.as_ref().map_or(0, |d| d.players.len());
            (n + 1, people + drawn)
        })
    }

    #[test]
    fn teams_are_there_near_the_camera() {
        let mut app = park(900.0);
        app.update();
        assert_eq!(there(&mut app), (0, 0));
        look_from(&mut app, 300.0);
        app.update();
        assert_eq!(there(&mut app), (2, 0));
        let practice = fields()[0].practice().unwrap();
        let expected = practice.players.len();
        look_from(&mut app, 40.0);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(there(&mut app), (2, expected));
        let world = app.world_mut();
        let meshes = world.query::<&Mesh3d>().iter(world).count();
        // Two pairs of goals (solid + netting), one ball, and 11 meshes per player body.
        assert_eq!(meshes, 2 * 2 + 1 + expected * 11);
        look_from(&mut app, 300.0);
        app.update();
        assert_eq!(there(&mut app), (2, 0));
        look_from(&mut app, 900.0);
        app.update();
        assert_eq!(there(&mut app), (0, 0));
    }

    #[test]
    fn they_play_on_a_slope() {
        let mut app = park(40.0);
        for _ in 0..8 {
            app.update();
        }
        let mut near_keeper = 0;
        let mut on_spot = 0;
        for _ in 0..900 {
            app.update();
            let t = app.world().resource::<Time<Virtual>>().elapsed_secs();
            let world = app.world_mut();
            let mut fields = world.query::<&Field>();
            let field = fields
                .iter(world)
                .find(|f| f.drawn.is_some())
                .expect("there is a practice");
            let (practice, drawn) = (
                field.practice.as_ref().unwrap(),
                field.drawn.as_ref().unwrap(),
            );
            let ball = world.get::<Transform>(drawn.ball).unwrap();
            let expected_plane = Plane::at(
                drawn.plane,
                Vec2::new(practice.ball(t).x, practice.ball(t).z),
            );
            assert!(
                (ball.translation.y - (practice.ball(t).y + expected_plane)).abs() < 1e-3,
                "ball height off slope"
            );
            for (k, player) in drawn.players.iter().enumerate() {
                let spot = practice.spot(k, t);
                let x = field.pitch.in_region(spot).x - field.pitch.goal.x;
                let own = world.get::<Transform>(player.own).unwrap().translation;
                assert!((own.y + 0.02 * x as f32).abs() < 0.03, "{k}: {own} {x}");
            }
            let gk_spot = practice.spot(KEEPER, t);
            let gk_ball = Vec2::new(practice.ball(t).x, practice.ball(t).z);
            if gk_ball.distance(gk_spot) < 0.65 && practice.ball(t).y > 0.5 {
                near_keeper += 1;
            }
            let spot_ball = Vec2::new(practice.ball(t).x - practice.spot_x, practice.ball(t).z);
            if spot_ball.length() < 0.05 && (practice.ball(t).y - 0.11).abs() < 0.02 {
                on_spot += 1;
            }
        }
        assert!(near_keeper > 20, "{near_keeper}");
        assert!(on_spot > 20, "{on_spot}");
    }

    #[test]
    fn kicks_and_catches_are_heard() {
        let heard = |app: &mut App| -> Vec<SoundAt> {
            let mut all = Vec::new();
            for _ in 0..1000 {
                app.update();
                let mut sounds = app.world_mut().resource_mut::<Messages<SoundAt>>();
                all.extend(sounds.drain());
            }
            all
        };
        let mut app = park(40.0);
        let sounds = heard(&mut app);
        for cue in [Cue::GlovePop, Cue::GloveCatch] {
            let count = sounds.iter().filter(|s| s.voice.cue == cue).count();
            assert!(count >= 1, "{cue:?} {count} in 20 s");
        }
        let centre = fields()[0].centre();
        for s in &sounds {
            let off = DVec2::new(s.at_m.x, s.at_m.z).distance(centre);
            assert!(off < 60.0, "{off}");
        }
        look_from(&mut app, 300.0);
        app.update();
        assert!(heard(&mut app).is_empty());
    }
}
