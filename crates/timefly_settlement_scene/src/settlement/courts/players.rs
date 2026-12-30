//! The people at tennis on the courts near the camera ([`timefly_settlement::tennis`]): each
//! player is an entity whose children are what moves of them, and each court's ball one more. A
//! rally's strokes are heard from where they are struck.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_geom::people::Skins;
use timefly_settlement::courts::PlacedCourts;
use timefly_settlement::tennis::{self, Noise, Player, Rally, Shape, facing, rallies};
use timefly_shell::audio::{Cue, SoundAt, Voice, play_at};
use timefly_shell::render_origin::RenderOrigin;

use crate::scene::PlantView;
use crate::settlement::players::{self, Body, COME_M, Drawn as Someone, GO_M, skins_at};

/// The most rallies put on their courts in a frame.
const NEW_A_FRAME: usize = 2;
/// The rallies on a block of courts, on its entity.
#[derive(Component)]
pub(in crate::settlement) struct Playing(Vec<Court>);

struct Court {
    rally: Rally,
    /// Where it is in the region.
    at: DVec2,
    /// Its players and ball while the camera is near.
    drawn: Option<Drawn>,
}

struct Drawn {
    root: Entity,
    ball: Entity,
    /// Each player's body and racket.
    players: [(Someone, Entity); 2],
}

/// Who plays on a block of `courts`, if anyone does.
pub(super) fn playing(courts: &PlacedCourts) -> Option<Playing> {
    let all: Vec<Court> = rallies(courts)
        .into_iter()
        .map(|rally| Court {
            at: tennis::in_region(courts, rally.middle),
            rally,
            drawn: None,
        })
        .collect();
    (!all.is_empty()).then_some(Playing(all))
}

/// The meshes of the players who have been seen, and the ball's.
#[derive(Default)]
pub(in crate::settlement) struct Kit {
    players: HashMap<(usize, Skins), Arc<Shape<Handle<Mesh>>>>,
    ball: Option<Handle<Mesh>>,
}

/// Puts the players on the courts that the camera comes near, and takes them off those it leaves.
pub(in crate::settlement) fn come_and_go(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut blocks: Query<(Entity, &mut Playing)>,
    mut kit: Local<Kit>,
) {
    let Some(view) = view else {
        return;
    };
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let mut new = 0;
    for (block, mut playing) in &mut blocks {
        // Only what changes is marked as changed.
        let courts = &mut playing.bypass_change_detection().0;
        for court in courts {
            let far = court.at.distance(eye);
            match &court.drawn {
                Some(drawn) if far > GO_M => {
                    commands.entity(drawn.root).try_despawn();
                    court.drawn = None;
                }
                None if far < COME_M && new < NEW_A_FRAME => {
                    new += 1;
                    let skins = skins_at(court.at, &view.grid);
                    let stores = (&mut commands, &mut *meshes, &mut *kit);
                    let drawn = put_on(stores, block, (&court.rally, skins));
                    court.drawn = Some(drawn);
                }
                _ => {}
            }
        }
    }
}

fn put_on(
    (commands, meshes, kit): (&mut Commands, &mut Assets<Mesh>, &mut Kit),
    block: Entity,
    (rally, skins): (&Rally, Skins),
) -> Drawn {
    let place = Transform::from_translation(rally.middle);
    let root = (place, Visibility::Inherited, ChildOf(block));
    let root = commands.spawn(root).id();
    let ball = kit
        .ball
        .get_or_insert_with(|| meshes.add(tennis::kit::tennis_ball()));
    let ball = (
        Mesh3d(ball.clone()),
        players::drawn(),
        Transform::from_translation(rally.ball(0.0)),
        ChildOf(root),
    );
    let ball = commands.spawn(ball).id();
    let players = [0, 1].map(|end| {
        let who = rally.players[end];
        let shape = kit.players.entry((who, skins)).or_insert_with(|| {
            let shape = Player::new(who).shape(skins);
            Arc::new(shape.map(|mesh| meshes.add(mesh)))
        });
        let own = Transform::from_rotation(facing(end));
        let own = commands.spawn((own, Visibility::Inherited, ChildOf(root)));
        let own = own.id();
        let pose = rally.pose(end, 0.0);
        let body = Body {
            trunk: &shape.trunk,
            arms: &shape.arms,
            legs: &shape.legs,
            shoe: &shape.shoe,
            head: shape.head,
        };
        let racket = (
            Mesh3d(shape.racket.clone()),
            players::drawn(),
            Transform::from_isometry(pose.racket),
            ChildOf(own),
        );
        let someone = body.put_on(commands, own, &pose.body);
        (someone, commands.spawn(racket).id())
    });
    Drawn {
        root,
        ball,
        players,
    }
}

/// Moves everyone who is on a court, and the balls.
pub(in crate::settlement) fn play(
    time: Res<Time<Virtual>>,
    view: Option<Res<PlantView>>,
    blocks: Query<&Playing>,
    mut places: Query<&mut Transform>,
) {
    let t = time.elapsed_secs();
    let eye = view.map(|v| v.camera_local_m);
    for court in blocks.iter().flat_map(|p| &p.0) {
        let Some(drawn) = &court.drawn else {
            continue;
        };
        for (end, (someone, racket)) in drawn.players.iter().enumerate() {
            let pose = court.rally.pose(end, t);
            someone.pose(&pose.body, &mut places);
            if let Ok(mut place) = places.get_mut(*racket) {
                *place = Transform::from_isometry(pose.racket);
            }
        }
        if let Ok(mut place) = places.get_mut(drawn.ball) {
            let far = eye.map_or(0.0, |e| DVec2::new(e.x, e.z).distance(court.at)) as f32;
            let size = players::ball_size(far);
            *place = Transform::from_translation(court.rally.ball(t)).with_scale(Vec3::splat(size));
        }
    }
}

/// Makes the noise of the ball on the strings and on the court, also behind the eye.
pub(in crate::settlement) fn sound(
    mut commands: Commands,
    time: Res<Time<Virtual>>,
    origin: Option<Res<RenderOrigin>>,
    blocks: Query<&Playing>,
    places: Query<(&GlobalTransform, &InheritedVisibility)>,
) {
    let (now, step) = (time.elapsed_secs(), time.delta_secs());
    let origin = origin.as_deref().copied().unwrap_or_default();
    for court in blocks.iter().flat_map(|p| &p.0) {
        let Some(drawn) = &court.drawn else {
            continue;
        };
        let Some((noise, at)) = court.rally.noise(now - step, now) else {
            continue;
        };
        let Ok((root, there)) = places.get(drawn.root) else {
            continue;
        };
        if !there.get() {
            continue;
        }
        let voice = match noise {
            Noise::Hit => Voice::of(Cue::TennisHit).at(-3.0),
            Noise::Bounce => Voice::of(Cue::TennisBounce).at(-11.0),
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
    use timefly_core::settlement::city::courts::{Courts, Layout, Look};
    use timefly_core::settlement::layout::OrientedRect;
    use timefly_core::terrain::LodSettings;

    use crate::settlement::players::BALL_MOST;
    use crate::settlement::scene_tests::region;

    /// A block of ten tennis courts at (500, 200).
    fn block() -> PlacedCourts {
        let rect = OrientedRect {
            centre: [500.0, 200.0],
            half: [36.0, 42.0],
            yaw: 0.4,
        };
        let courts = Courts {
            layout: Layout::Tennis,
            look: Look::Green,
            count: [2, 5],
            fenced: true,
        };
        PlacedCourts::new(rect, courts, |_, _| 3.0, |_, _| false)
    }

    /// The block with the camera `east` of it (m), at 50 frames a second.
    fn park(east: f64) -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            TransformPlugin,
            VisibilityPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
        .add_message::<SoundAt>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .add_systems(Update, (come_and_go, play, sound).chain());
        look_from(&mut app, east);
        let playing = playing(&block()).expect("some of ten courts are played on");
        let place = Transform::from_xyz(500.0, 3.0, 200.0);
        app.world_mut()
            .spawn((playing, place, Visibility::Inherited));
        app
    }

    fn look_from(app: &mut App, east: f64) {
        app.insert_resource(PlantView {
            grid: region(40.7, -74.0, 2026, |_, _| 5.0),
            settings: LodSettings::region(),
            camera_local_m: DVec3::new(500.0 + east, 10.0, 200.0),
            heading: DVec2::X,
        });
    }

    /// How many things are drawn, and how many rallies there are and are on.
    fn drawn(app: &mut App) -> (usize, usize, usize) {
        let world = app.world_mut();
        let meshes = world.query::<&Mesh3d>().iter(world).count();
        let courts = &world.query::<&Playing>().single(world).unwrap().0;
        let on = courts.iter().filter(|c| c.drawn.is_some()).count();
        (meshes, courts.len(), on)
    }

    /// Players come a few at a time to the courts the camera nears, and are gone once it leaves.
    #[test]
    fn players_are_there_near_the_camera() {
        let mut app = park(400.0);
        app.update();
        let (meshes, all, on) = drawn(&mut app);
        assert!((3..=9).contains(&all), "{all} of 10 courts");
        assert_eq!((meshes, on), (0, 0));
        look_from(&mut app, 60.0);
        app.update();
        assert_eq!(drawn(&mut app).2, NEW_A_FRAME);
        for _ in 0..5 {
            app.update();
        }
        let (meshes, _, on) = drawn(&mut app);
        assert_eq!(on, all);
        // A ball, and two players of a trunk, arms, legs, shoes and a racket; heads get theirs
        // from the people's plugin.
        assert_eq!(meshes, on * (1 + 2 * 12));
        look_from(&mut app, 400.0);
        app.update();
        let (meshes, _, on) = drawn(&mut app);
        assert_eq!((meshes, on), (0, 0));
    }

    /// The ball flies and the players move with it; far off the ball is drawn larger.
    #[test]
    fn they_play() {
        let mut app = park(100.0);
        for _ in 0..8 {
            app.update();
        }
        let world = app.world_mut();
        let first = &world.query::<&Playing>().single(world).unwrap().0[0];
        let drawn = first.drawn.as_ref().unwrap();
        let (ball, trunk) = (drawn.ball, drawn.players[0].0.trunk());
        let at = |app: &App, one: Entity| *app.world().get::<Transform>(one).unwrap();
        let before = [ball, trunk].map(|one| at(&app, one));
        assert_eq!(before[0].scale, Vec3::splat(BALL_MOST));
        let mut most = [0.0_f32; 2];
        for _ in 0..50 {
            app.update();
            for (k, one) in [ball, trunk].into_iter().enumerate() {
                let far = at(&app, one).translation.distance(before[k].translation);
                most[k] = most[k].max(far);
            }
        }
        assert!(most[0] > 5.0 && most[1] > 0.02, "{most:?}");
    }

    /// Each rally on a court is heard, from that court; nobody is heard once the camera is gone.
    #[test]
    fn strokes_are_heard() {
        let heard = |app: &mut App| -> Vec<SoundAt> {
            let mut all = Vec::new();
            for _ in 0..100 {
                app.update();
                let mut sounds = app.world_mut().resource_mut::<Messages<SoundAt>>();
                all.extend(sounds.drain());
            }
            all
        };
        let mut app = park(60.0);
        let sounds = heard(&mut app);
        let (_, all, _) = drawn(&mut app);
        for cue in [Cue::TennisHit, Cue::TennisBounce] {
            let of = sounds.iter().filter(|s| s.voice.cue == cue).count();
            // Two seconds, in which each ball is struck once or twice.
            assert!((all..=3 * all).contains(&of), "{cue:?} {of} of {all}");
        }
        for s in &sounds {
            let off = s.at_m - DVec3::new(500.0, 3.0, 200.0);
            assert!(off.length() < 60.0 && off.y > -0.1, "{off}");
        }
        look_from(&mut app, 400.0);
        app.update();
        assert!(heard(&mut app).is_empty());
    }
}
