//! The practice games on the ball fields near the camera ([`timefly_settlement::baseball`]): the
//! backstop behind each home plate, and on some fields the two teams, the umpire and the ball.
//! Pitches are heard as they are caught, and bats as they are swung. The ball fields of the
//! stadiums ([`BallGrounds`]) have games as well, on the ground of the stadium's model.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_core::deep_time::YearCe;
use timefly_core::terrain::drawn_ground_m;
use timefly_geom::people::Skins;
use timefly_landmarks::stadium::Infield;
use timefly_settlement::baseball::kit::{Key, baseball};
use timefly_settlement::baseball::{Diamond, Game, Noise, RUBBER_M, Shape, backstop};
use timefly_shell::audio::{Cue, SoundAt, Voice, play_at};
use timefly_shell::render_origin::RenderOrigin;

use super::courts::Stands;
use super::players::{self, Body, COME_M, Drawn as Someone, GO_M, skins_at};
use super::tiles::SettlementTiles;
use crate::landmarks::ball_grounds::{BallGround, BallGrounds};
use crate::scene::PlantView;

/// Within how far (m) of the camera a field's backstop stands, past how far it is gone, and the
/// most that are put up in a frame.
const STANDS_M: f64 = 500.0;
const KEEP_M: f64 = 560.0;
const NEW_A_FRAME: usize = 2;
/// How often (s) it is looked for how far someone walks in a game.
const LOOK_S: f32 = 1.0;

/// How far (m) home plate is from what is behind it in a stadium, at the least.
const STADIUM_BEHIND_M: f32 = 6.0;

/// A ball field near the camera, on an entity at its home plate.
#[derive(Component)]
pub(super) struct Field {
    diamond: Diamond,
    /// Where its mound is in the region.
    mound: DVec2,
    /// The stadium's ground that it is on, if it is in one.
    infield: Option<Infield>,
    /// The game on it, if there is one.
    game: Option<Game>,
    /// Its players and ball while the camera is near.
    drawn: Option<Drawn>,
}

struct Drawn {
    root: Entity,
    ball: Entity,
    players: Vec<Player>,
}

struct Player {
    own: Entity,
    slope: Slope,
    body: Someone,
    glove: Option<Entity>,
    bat: Option<Entity>,
}

/// The ground (m, from that at home plate) where someone walks.
enum Slope {
    /// At the two ends of it.
    Ends([(Vec2, f32); 2]),
    Stadium(Infield),
}

impl Slope {
    fn at(&self, p: Vec2) -> f32 {
        match self {
            Slope::Ends([(a, low), (b, high)]) => {
                let (a, b) = (*a, *b);
                let along = (p - a).dot(b - a) / (b - a).length_squared().max(1e-3);
                low.lerp(*high, along.clamp(0.0, 1.0))
            }
            Slope::Stadium(infield) => infield.height_m(p),
        }
    }
}

/// The ground (m, from that at home plate) at `p` of a `diamond`.
fn ground(view: &PlantView, diamond: &Diamond, p: Vec2) -> f32 {
    let at = |p: DVec2| drawn_ground_m(&view.grid, &view.settings, p.x, p.y, 0);
    at(diamond.in_region(p)) - at(diamond.home)
}

impl Field {
    /// The field of a stadium, with its game in `year`.
    fn stadium(ground: &BallGround, year: YearCe) -> Field {
        let laid = ground.infield.field;
        let diamond = Diamond {
            home: ground.home,
            yaw: ground.yaw,
            scale: laid.scale,
            sides_m: [laid.foul_m; 2],
            behind_m: STADIUM_BEHIND_M,
        };
        Field {
            mound: diamond.in_region(Vec2::X * RUBBER_M * diamond.scale),
            game: diamond.stadium_game(year),
            infield: Some(ground.infield),
            diamond,
            drawn: None,
        }
    }
}

/// Marks a stadium whose fields are open.
#[derive(Component)]
pub(super) struct Open;

/// Opens the fields of the stadiums that have been drawn.
pub(super) fn open(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    new: Query<(Entity, &BallGrounds), Without<Open>>,
) {
    let Some(view) = view else {
        return;
    };
    let year = view.grid.spec.snapshot.year();
    for (stadium, grounds) in &new {
        commands.entity(stadium).insert(Open);
        for ground in &grounds.0 {
            commands.spawn((
                Field::stadium(ground, year.into()),
                ground.place(),
                Visibility::Inherited,
                ChildOf(stadium),
            ));
        }
    }
}

/// The fields that have their backstops, by tile and number, and what those are made of.
#[derive(Default)]
pub(super) struct Backstops {
    built: HashMap<(Entity, usize), Entity>,
    stands: Stands,
}

/// Puts up the backstops of the fields the camera comes near, and takes down those it leaves.
pub(super) fn draw(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut backstops: Local<Backstops>,
) {
    let Some(view) = view else {
        return;
    };
    let Backstops { built, stands } = &mut *backstops;
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut wanted = HashSet::new();
    let mut new = Vec::new();
    for (key, tile) in tiles.shown().filter(|t| t.0.distance_m(eye) < KEEP_M) {
        for (k, diamond) in tile.layout.diamonds.iter().enumerate() {
            let far = diamond.home.distance(eye);
            let id = (tile.entity, k);
            if built.contains_key(&id) && far < KEEP_M {
                wanted.insert(id);
            } else if far < STANDS_M && new.len() < NEW_A_FRAME {
                new.push((id, DVec2::from(key.rect().min_m), *diamond));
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
    for (id, anchor, diamond) in new {
        let at = (diamond.home - anchor).as_vec2();
        let [x, z] = diamond.home.to_array();
        let high = drawn_ground_m(&view.grid, &view.settings, x, z, 0);
        let field = Field {
            diamond,
            mound: diamond.in_region(Vec2::X * RUBBER_M * diamond.scale),
            infield: None,
            game: diamond.game(),
            drawn: None,
        };
        let place =
            Transform::from_xyz(at.x, high, at.y).with_rotation(Quat::from_rotation_y(diamond.yaw));
        let field = commands
            .spawn((field, place, Visibility::Inherited, ChildOf(id.0)))
            .id();
        let parts = backstop::model(&diamond, |p| ground(&view, &diamond, p));
        let stores = (&mut *meshes, &mut *materials, &mut *images);
        stands.put(&mut commands, stores, field, parts);
        built.insert(id, field);
    }
}

/// The meshes of the players who have been seen, and the ball's.
#[derive(Default)]
pub(super) struct Kit {
    players: HashMap<(Key, Skins), Arc<Shape<Handle<Mesh>>>>,
    ball: Option<Handle<Mesh>>,
}

/// Puts the teams on the fields that the camera comes near, and takes them off those it leaves.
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
        // Only what changes is marked as changed.
        let field = field.bypass_change_detection();
        let far = field.mound.distance(eye);
        match (&field.drawn, &field.game) {
            (Some(drawn), _) if far > GO_M => {
                commands.entity(drawn.root).try_despawn();
                field.drawn = None;
            }
            // A game has a dozen people: one a frame.
            (None, Some(game)) if far < COME_M && new == 0 => {
                new += 1;
                let slope = |ends: [Vec2; 2]| match field.infield {
                    Some(infield) => Slope::Stadium(infield),
                    None => Slope::Ends(ends.map(|p| (p, ground(&view, &field.diamond, p)))),
                };
                let skins = skins_at(field.mound, &view.grid);
                let stores = (&mut commands, &mut *meshes, &mut *kit);
                field.drawn = Some(put_on(stores, entity, (game, skins), slope));
            }
            _ => {}
        }
    }
}

fn put_on(
    (commands, meshes, kit): (&mut Commands, &mut Assets<Mesh>, &mut Kit),
    field: Entity,
    (game, skins): (&Game, Skins),
    slope: impl Fn([Vec2; 2]) -> Slope,
) -> Drawn {
    let root = (Transform::default(), Visibility::Inherited, ChildOf(field));
    let root = commands.spawn(root).id();
    let ball = kit.ball.get_or_insert_with(|| meshes.add(baseball()));
    let ball = (
        Mesh3d(ball.clone()),
        players::drawn(),
        Transform::from_translation(game.ball(0.0)),
        ChildOf(root),
    );
    let ball = commands.spawn(ball).id();
    let sees = game.sees(0.0);
    let players = game.players.iter().enumerate().map(|(k, player)| {
        let shape = kit
            .players
            .entry((player.who.key(), skins))
            .or_insert_with(|| {
                let shape = player.who.shape(skins);
                Arc::new(shape.map(|mesh| meshes.add(mesh)))
            });
        let own = (Transform::default(), Visibility::Inherited, ChildOf(root));
        let own = commands.spawn(own).id();
        let pose = game.pose(k, 0.0, sees);
        let body = Body {
            trunk: &shape.trunk,
            arms: &shape.arms,
            legs: &shape.legs,
            shoe: &shape.shoe,
            head: shape.head,
        };
        let body = body.put_on(commands, own, &pose.body);
        let mut hold = |mesh: &Option<Handle<Mesh>>, at: Isometry3d| {
            let mesh = mesh.clone()?;
            let place = Transform::from_isometry(at);
            let held = (Mesh3d(mesh), players::drawn(), place, ChildOf(own));
            Some(commands.spawn(held).id())
        };
        Player {
            own,
            slope: slope(walks(game, k)),
            body,
            glove: hold(&shape.glove, pose.glove),
            bat: hold(&shape.bat, pose.bat),
        }
    });
    let players = players.collect();
    Drawn {
        root,
        ball,
        players,
    }
}

/// The two spots furthest apart, or about so, that the `k`th player comes to in a round.
fn walks(game: &Game, k: usize) -> [Vec2; 2] {
    let n = (game.round_s() / LOOK_S) as usize;
    let spots = || (0..n).map(|i| game.spot(k, i as f32 * LOOK_S));
    let furthest = |from: Vec2| {
        spots()
            .max_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
            .unwrap_or(from)
    };
    let one = furthest(game.spot(k, 0.0));
    [one, furthest(one)]
}

/// Moves everyone who is in a game, and the balls.
pub(super) fn play(
    time: Res<Time<Virtual>>,
    view: Option<Res<PlantView>>,
    fields: Query<&Field>,
    mut places: Query<&mut Transform>,
) {
    let t = time.elapsed_secs();
    let eye = view.map(|v| DVec2::new(v.camera_local_m.x, v.camera_local_m.z));
    for field in &fields {
        let (Some(game), Some(drawn)) = (&field.game, &field.drawn) else {
            continue;
        };
        let sees = game.sees(t);
        let mut put = |one: Entity, to: Transform| {
            if let Ok(mut place) = places.get_mut(one) {
                *place = to;
            }
        };
        let mut poses = Vec::with_capacity(drawn.players.len());
        for (k, player) in drawn.players.iter().enumerate() {
            let pose = game.pose(k, t, sees);
            let high = player.slope.at(game.spot(k, t));
            put(player.own, Transform::from_xyz(0.0, high, 0.0));
            for (held, at) in [(player.glove, pose.glove), (player.bat, pose.bat)] {
                if let Some(held) = held {
                    put(held, Transform::from_isometry(at));
                }
            }
            poses.push(pose);
        }
        let far = eye.map_or(0.0, |e| e.distance(field.mound)) as f32;
        let ball = game.ball(t) + Vec3::Y * high_of(drawn, game, t);
        let size = Vec3::splat(players::ball_size(far));
        put(
            drawn.ball,
            Transform::from_translation(ball).with_scale(size),
        );
        for (player, pose) in drawn.players.iter().zip(&poses) {
            player.body.pose(&pose.body, &mut places);
        }
    }
}

/// How much higher (m) the ground is under the ball than at home: it goes to and fro between the
/// pitcher and the catcher.
fn high_of(drawn: &Drawn, game: &Game, t: f32) -> f32 {
    let of = |k: usize| {
        let spot = game.spot(k, t);
        (spot.x, drawn.players[k].slope.at(spot))
    };
    let [(mound, up), (plate, down)] = Game::BATTERY.map(of);
    let along = (game.ball(t).x - plate) / (mound - plate);
    down.lerp(up, along.clamp(0.0, 1.0))
}

/// Makes the noise of gloves and bats, also behind the eye.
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
        let (Some(game), Some(drawn)) = (&field.game, &field.drawn) else {
            continue;
        };
        let Some((noise, at)) = game.noise(now - step, now) else {
            continue;
        };
        let Ok((root, there)) = places.get(drawn.root) else {
            continue;
        };
        if !there.get() {
            continue;
        }
        let voice = match noise {
            Noise::Pop => Voice::of(Cue::GlovePop).at(-3.0),
            Noise::Catch => Voice::of(Cue::GloveCatch).at(-9.0),
            Noise::Swish => Voice::of(Cue::BatSwish).at(-10.0),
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
    use timefly_core::landmarks::params::Params;
    use timefly_core::terrain::LodSettings;
    use timefly_landmarks::models::{Lod, Model};
    use timefly_landmarks::stadium::BallField;
    use timefly_settlement::tiles::{SettlementTileKey, TileLayout};

    use crate::settlement::players::BALL_MOST;
    use crate::settlement::scene_tests::{region, shown_tile};

    /// Two fields, one with a game on it and one without.
    fn fields() -> [Diamond; 2] {
        let all = (0..60).map(|k| Diamond {
            home: DVec2::new(300.0 + 4.0 * f64::from(k), 200.0),
            yaw: 0.6,
            scale: 1.0,
            sides_m: [84.0, 90.0],
            behind_m: 6.0,
        });
        let (played, empty): (Vec<_>, Vec<_>) = all.partition(|d| d.game().is_some());
        [played[0], empty[0]]
    }

    /// The fields on ground that falls away to the east, with the camera `east` of the first
    /// mound (m), at 50 frames a second.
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
        .add_systems(Update, (draw, open, come_and_go, play, sound).chain());
        look_from(&mut app, east);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let place = (Transform::default(), Visibility::Inherited);
        let entity = app.world_mut().spawn(place).id();
        let layout = TileLayout {
            diamonds: fields().to_vec(),
            ..default()
        };
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.insert(key, shown_tile(key, entity, layout));
        app
    }

    fn look_from(app: &mut App, east: f64) {
        let mound = fields()[0].in_region(Vec2::X * RUBBER_M);
        app.insert_resource(PlantView {
            grid: region(40.7, -74.0, 2026, |x, _| 50.0 - 0.02 * x as f32),
            settings: LodSettings::region(),
            camera_local_m: DVec3::new(mound.x + east, 60.0, mound.y),
            heading: DVec2::X,
        });
    }

    /// How many backstops stand, and how many people there are.
    fn there(app: &mut App) -> (usize, usize) {
        let world = app.world_mut();
        let mut fields = world.query::<&Field>();
        fields.iter(world).fold((0, 0), |(n, people), f| {
            let drawn = f.drawn.as_ref().map_or(0, |d| d.players.len());
            (n + 1, people + drawn)
        })
    }

    /// Every field near the camera has its backstop, and one of them a game while it is nearer.
    #[test]
    fn teams_are_there_near_the_camera() {
        let mut app = park(900.0);
        app.update();
        assert_eq!(there(&mut app), (0, 0));
        look_from(&mut app, 300.0);
        app.update();
        assert_eq!(there(&mut app), (2, 0));
        look_from(&mut app, 60.0);
        for _ in 0..3 {
            app.update();
        }
        let (stands, people) = there(&mut app);
        assert_eq!((stands, people), (2, 12));
        let world = app.world_mut();
        let meshes = world.query::<&Mesh3d>().iter(world).count();
        // Two backstops of rails and wire, a ball, and people of a trunk, arms, legs and shoes,
        // all but the umpire with a glove or a bat; heads get theirs from the people's plugin.
        assert_eq!(meshes, 2 * 2 + 1 + 12 * 11 + 11);
        look_from(&mut app, 300.0);
        app.update();
        assert_eq!(there(&mut app), (2, 0));
        look_from(&mut app, 900.0);
        app.update();
        assert_eq!(there(&mut app), (0, 0));
    }

    /// The ball goes from hand to hand, though the pitcher stands lower than the catcher, and each
    /// player stands on the ground.
    #[test]
    fn they_play_on_a_slope() {
        let mut app = park(100.0);
        for _ in 0..8 {
            app.update();
        }
        let mut held = [0; 2];
        for _ in 0..900 {
            app.update();
            let t = app.world().resource::<Time<Virtual>>().elapsed_secs();
            let world = app.world_mut();
            let mut fields = world.query::<&Field>();
            let field = fields
                .iter(world)
                .find(|f| f.drawn.is_some())
                .expect("there is a game");
            let (game, drawn) = (field.game.as_ref().unwrap(), field.drawn.as_ref().unwrap());
            let at = |one: Entity| *world.get::<Transform>(one).unwrap();
            let ball = at(drawn.ball);
            assert_eq!(ball.scale, Vec3::splat(BALL_MOST));
            for (k, holds) in Game::BATTERY.into_iter().zip(&mut held) {
                let (player, spot) = (&drawn.players[k], game.spot(k, t));
                let x = field.diamond.in_region(spot).x - field.diamond.home.x;
                let own = at(player.own).translation;
                assert!((own.y + 0.02 * x as f32).abs() < 0.03, "{k}: {own} {x}");
                let glove = own + at(player.glove.unwrap()).translation;
                *holds += usize::from(glove.distance(ball.translation) < 0.14);
            }
        }
        assert!(held.iter().all(|n| *n > 20), "{held:?}");
    }

    /// A stadium has a game from when shirts have logos on them, on the ground of its model.
    #[test]
    fn stadiums_have_teams() {
        let ground = |home: DVec2| BallGround {
            infield: Infield {
                field: BallField {
                    plate: Vec2::new(-50.0, 0.0),
                    out: Vec2::X,
                    scale: 1.0,
                    foul_m: 84.0,
                },
                y: 0.4,
                drop_m: 0.15,
            },
            home,
            yaw: 0.0,
        };
        for (year, people) in [(1929, 0), (1974, 12)] {
            let mut app = park(900.0);
            let eye = DVec3::new(1700.0, 60.0, 0.0);
            app.insert_resource(PlantView {
                grid: region(40.7, -74.0, year, |_, _| 9.0),
                settings: LodSettings::region(),
                camera_local_m: eye,
                heading: DVec2::X,
            });
            let place = (Transform::from_xyz(1700.0, 9.0, 0.0), Visibility::Inherited);
            let grounds = BallGrounds(vec![ground(DVec2::new(1650.0, 0.0))]);
            let stadium = app.world_mut().spawn((place, grounds)).id();
            for _ in 0..4 {
                app.update();
            }
            assert_eq!(there(&mut app), (1, people), "{year}");
            let world = app.world_mut();
            let mut fields = world.query::<(&Field, &GlobalTransform)>();
            let (field, at) = fields.single(world).unwrap();
            assert!(at.translation().distance(Vec3::new(1650.0, 9.4, 0.0)) < 1e-3);
            if let Some(drawn) = &field.drawn {
                // The pitcher is up on the mound, and an outfielder a step below the infield.
                let high = |k: usize| {
                    let own = world.get::<Transform>(drawn.players[k].own).unwrap();
                    own.translation.y
                };
                assert!(high(0) > 0.2, "{}", high(0));
                assert!((high(8) + 0.15).abs() < 1e-3, "{}", high(8));
            }
            app.world_mut().entity_mut(stadium).despawn();
            app.update();
            assert_eq!(there(&mut app), (0, 0));
        }
    }

    /// How many ball fields of `model` there are, each with room for its teams clear of what
    /// stands there.
    fn roomy_fields(id: &str, model: &Model) -> usize {
        for infield in &model.infields {
            let laid = infield.field;
            let ground = BallGround {
                infield: *infield,
                home: laid.plate.as_dvec2(),
                yaw: (-laid.out.y).atan2(laid.out.x),
            };
            let field = Field::stadium(&ground, YearCe(2026.0));
            let game = field.game.unwrap();
            assert_eq!(game.players.len(), 12, "{id}");
            for k in 0..12 {
                let at = field.diamond.in_region(game.spot(k, 0.0)).as_vec2();
                let chest = Vec3::new(at.x, infield.y + 1.5, at.y);
                let hit = model.colliders.iter().any(|c| {
                    let off = Quat::from_rotation_y(-c.yaw) * (chest - c.centre);
                    off.abs().cmple(c.half).all()
                });
                assert!(!hit, "{id} {k} {at}");
            }
        }
        model.infields.len()
    }

    /// In every stadium that has one, the whole field is clear of the stands; one that is always
    /// closed has nobody in it.
    #[test]
    fn stadium_fields_have_room() {
        let mut fields = 0;
        for entry in &timefly_core::landmarks::stadiums::shipped().entries {
            for stage in &entry.stages {
                let Params::Stadium(params) = &stage.params else {
                    continue;
                };
                let model = timefly_landmarks::stadium::open_ground(params, Lod::Mid);
                let of_it = model.map_or(0, |m| roomy_fields(&entry.id, &m));
                assert!(of_it == 0 || entry.id != "stadium-tokyo-dome");
                fields += of_it;
            }
        }
        assert!((30..50).contains(&fields), "{fields}");
    }

    /// The ballparks with models of their own have them as well, and so does SkyDome, whose roof
    /// opens.
    #[test]
    fn named_ballparks_have_room() {
        for (id, lat, lon) in [
            ("boston-fenway-park", 42.34639, -71.09778),
            ("kansascity-kauffman-stadium", 39.0514, -94.4806),
            ("toronto-skydome", 43.64154, -79.38915),
        ] {
            let spec = region(lat, lon, 2026, |_, _| 5.0).spec;
            let placed = timefly_core::landmarks::for_region(&spec);
            let park = placed.iter().find(|p| p.entry.id == id).expect(id);
            let model = timefly_landmarks::model_of(park, Lod::Mid, &default()).expect(id);
            assert_eq!(roomy_fields(id, &model), 1);
        }
    }

    /// Each pitch is heard as it is caught, and from there; nothing is once the camera is gone.
    #[test]
    fn catches_are_heard() {
        let heard = |app: &mut App| -> Vec<SoundAt> {
            let mut all = Vec::new();
            for _ in 0..1000 {
                app.update();
                let mut sounds = app.world_mut().resource_mut::<Messages<SoundAt>>();
                all.extend(sounds.drain());
            }
            all
        };
        let mut app = park(60.0);
        let sounds = heard(&mut app);
        for cue in [Cue::GlovePop, Cue::GloveCatch] {
            let of = sounds.iter().filter(|s| s.voice.cue == cue).count();
            assert!((1..=3).contains(&of), "{cue:?} {of} in 20 s");
        }
        let home = fields()[0].home;
        for s in &sounds {
            let off = DVec2::new(s.at_m.x, s.at_m.z).distance(home);
            assert!(off < 22.0, "{off}");
        }
        look_from(&mut app, 300.0);
        app.update();
        assert!(heard(&mut app).is_empty());
    }
}
