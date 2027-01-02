use bevy::math::DVec2;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::{biome::BiomeClass, grid::SURFACE_SHORE};
use timefly_core::terrain::{LodSettings, blended_height_m, drawn_ground_m};
use timefly_core::vegetation::continent::Continent;
use timefly_core::vegetation::place::fixtures::grid_with;
use timefly_people::bathers::{Act, Bather};

use super::shore::Party;
use super::*;
use timefly_plant_models::beach::things::What;

/// A beach that falls to the sea along `x`, its waterline at 0.
fn beach(lat: f64, lon: f64, biome: BiomeClass) -> RegionGrid {
    let at = geo_to_render(latlon_to_geo(lat, lon));
    let fall = |x: f64, _| (-x / 30.0) as f32;
    let mut grid = grid_with(at, YearsBp(0.0), biome, Continent::Americas, 0, fall);
    for f in [&mut grid.inner, &mut grid.apron] {
        f.water_level_m_mut().fill(0.0);
        for s in f.surface_mut() {
            (s[2], s[3]) = (0, SURFACE_SHORE);
        }
        for e in f.ecology_mut() {
            e[timefly_core::region::grid::ECOLOGY_CONTINENT] =
                timefly_core::region::grid::encode_continent_shore(
                    0,
                    timefly_core::region::shore::ShoreLevels::default(),
                );
            e[3] = 0;
        }
    }
    grid
}

/// Everyone on 300 m of `grid`'s shore, with a town this far (m) away.
fn crowd_with(grid: &RegionGrid, town_m: f64, allow_volleyball: bool) -> Vec<Party> {
    let shore = Shore {
        grid,
        settings: &LodSettings::region(),
        near_town: Box::new(|_, far| far >= town_m),
        taken: Box::new(|_| Some(false)),
        allow_volleyball,
    };
    let cells = (-3..3).flat_map(|z| (-3..3).map(move |x| IVec2::new(x, z)));
    cells.map(|cell| shore.people(cell).unwrap()).collect()
}

fn crowd(grid: &RegionGrid, town_m: f64) -> Vec<Party> {
    crowd_with(grid, town_m, true)
}

fn count(parties: &[Party]) -> usize {
    parties.iter().map(|p| p.bathers.len()).sum()
}

const RIO: (f64, f64, BiomeClass) = (-22.97, -43.18, BiomeClass::TropicalRainforest);

/// People lie on dry sand, and stand on the floor of the sea with their heads out of it.
#[test]
fn everyone_is_where_they_can_be() {
    let grid = beach(RIO.0, RIO.1, RIO.2);
    let ground = |p: DVec2| drawn_ground_m(&grid, &LodSettings::region(), p.x, p.y, 0);
    let parties = crowd(&grid, 100.0);
    let (mut wet, mut dry) = (0, 0);
    let mut all: Vec<Vec3> = Vec::new();
    for party in &parties {
        for Bather { at, act, .. } in &party.bathers {
            let p = party.at.xz() + at.as_dvec3().xz();
            let deep = at.y - ground(p);
            match *act {
                Act::Bask => {
                    dry += 1;
                    assert!((0.0..0.06).contains(&deep) && at.y > 0.1, "{at} {deep}");
                }
                Act::Stand { deep: said } | Act::Splash { deep: said } => {
                    assert!(said > 0.0, "nobody stands statically on dry sand");
                    wet += 1;
                    assert!((said - deep).abs() < 0.01 && said < 1.4, "{said} {deep}");
                }
                Act::Round { .. } | Act::Float | Act::Tread => {
                    wet += 1;
                    assert!(deep > 1.25 && deep < 3.0, "{deep}");
                }
                other => panic!("nobody does {other:?} at a beach"),
            }
            let here = (party.at + at.as_dvec3()).as_vec3();
            assert!(all.iter().all(|q| q.distance(here) > 0.7), "{here}");
            all.push(here);
        }
    }
    assert!(wet > 30 && dry > 40, "{wet} in the sea, {dry} on the sand");
}

#[test]
fn towels_lie_on_the_sand() {
    let grid = beach(RIO.0, RIO.1, RIO.2);
    let parties = crowd(&grid, 100.0);
    let props = || (parties.iter()).flat_map(|p| p.props.iter().map(|one| (p.at, one)));
    let many = |what| props().filter(|(_, one)| one.what == what).count();
    let kinds = [What::Towel, What::Umbrella, What::Bag].map(many);
    assert!(kinds[0] > 50 && kinds[1] > 10 && kinds[2] > 10, "{kinds:?}");
    for (at, towel) in props().filter(|(_, one)| one.what == What::Towel) {
        for end in [Vec3::X, Vec3::NEG_X, 0.4 * Vec3::Z, 0.4 * Vec3::NEG_Z] {
            let p = at + (towel.at + towel.turn * end).as_dvec3();
            let over = p.y as f32 - blended_height_m(&grid, p.x, p.z);
            assert!((-0.03..0.07).contains(&over), "{over} m over the sand");
        }
    }
    assert!(parties.iter().any(|p| things::mesh(&p.props).is_some()));
}

/// More come the nearer a town is, and nobody where there is none, where it is cold, or where the
/// custom is another.
#[test]
fn people_come_from_towns_to_warm_beaches() {
    let grid = beach(RIO.0, RIO.1, RIO.2);
    let [near, far, none] = [100.0, 800.0, 5_000.0].map(|m| count(&crowd(&grid, m)));
    assert!(
        near > 2 * far && far > 10 && none == 0,
        "{near} {far} {none}"
    );
    let cold = beach(65.0, 25.4, BiomeClass::Boreal);
    assert_eq!(count(&crowd(&cold, 100.0)), 0);
    let bathed = |lat, lon| count(&crowd(&beach(lat, lon, BiomeClass::HotDesert), 100.0)) > 0;
    let modest = [(21.5, 39.1), (24.8, 67.0), (13.05, 80.28)];
    let easy = [(40.57, -73.98), (32.08, 34.76), (25.2, 55.25), (15.0, 73.9)];
    assert_eq!(modest.map(|(lat, lon)| bathed(lat, lon)), [false; 3]);
    assert_eq!(easy.map(|(lat, lon)| bathed(lat, lon)), [true; 4]);
}

#[test]
fn squares_prune_spawn_party_and_populate_shore_manage_entities() {
    use bevy::MinimalPlugins;
    use bevy::app::{App, Update};
    use bevy::asset::AssetPlugin;

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(RenderOrigin::default())
        .add_systems(Startup, volleyball::setup);
    app.update();
    let cloth = Cloth(Handle::default());
    let grid = Arc::new(beach(RIO.0, RIO.1, RIO.2));
    let other_grid = Arc::new(beach(RIO.0, RIO.1, RIO.2));
    let parties = crowd(&grid, 100.0);
    let nonempty = parties.iter().find(|p| !p.bathers.is_empty()).unwrap();
    let empty = Party {
        at: DVec3::ZERO,
        bathers: Vec::new(),
        props: Vec::new(),
        volleyball: None,
    };

    // spawn_party: empty -> None, non-empty -> Some(entity) with Beach & Bathers.
    let mut spawned = None;
    let mut empty_out = Some(Entity::PLACEHOLDER);
    let origin = *app.world().resource::<RenderOrigin>();
    app.world_mut()
        .resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            let look = world.resource::<volleyball::VolleyballLook>().clone();
            let mut commands = world.commands();
            empty_out = spawn_party(
                &mut commands,
                &grid,
                &origin,
                &cloth,
                &look,
                &mut meshes,
                &empty,
            );
            spawned = spawn_party(
                &mut commands,
                &grid,
                &origin,
                &cloth,
                &look,
                &mut meshes,
                nonempty,
            );
        });
    app.world_mut().flush();
    assert!(empty_out.is_none());
    let spawned = spawned.expect("spawned beach party");
    assert!(app.world().get::<Beach>(spawned).is_some());

    // Squares::prune: near stays, far despawns, grid change & !here despawn.
    let mut squares = Squares {
        grid: Arc::downgrade(&grid),
        ..Default::default()
    };
    squares.seen.insert(IVec2::ZERO, Some(spawned));
    app.world_mut().commands();
    {
        let mut commands = app.world_mut().commands();
        squares.prune(&mut commands, &grid, IVec2::ZERO, true);
    }
    app.world_mut().flush();
    assert!(squares.seen.contains_key(&IVec2::ZERO));

    {
        let mut commands = app.world_mut().commands();
        squares.prune(&mut commands, &grid, IVec2::new(50, 0), true);
    }
    app.world_mut().flush();
    assert!(squares.seen.is_empty());
    assert!(app.world().get_entity(spawned).is_err());

    let extra = app.world_mut().spawn_empty().id();
    squares.seen.insert(IVec2::ZERO, Some(extra));
    {
        let mut commands = app.world_mut().commands();
        squares.prune(&mut commands, &other_grid, IVec2::ZERO, true);
    }
    app.world_mut().flush();
    assert!(squares.seen.is_empty());

    let extra2 = app.world_mut().spawn_empty().id();
    squares.grid = Arc::downgrade(&other_grid);
    squares.seen.insert(IVec2::ZERO, Some(extra2));
    {
        let mut commands = app.world_mut().commands();
        squares.prune(&mut commands, &other_grid, IVec2::ZERO, false);
    }
    app.world_mut().flush();
    assert!(squares.seen.is_empty());

    // populate_shore respects NEW_A_FRAME cap and skips already-seen cells.
    let mut squares = Squares::default();
    let shore = Shore {
        grid: &grid,
        settings: &LodSettings::region(),
        near_town: Box::new(|_, far| far >= 100.0),
        taken: Box::new(|_| Some(false)),
        allow_volleyball: true,
    };
    app.world_mut()
        .resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            let look = world.resource::<volleyball::VolleyballLook>().clone();
            let mut commands = world.commands();
            populate_shore(
                &mut commands,
                &mut squares,
                &shore,
                &origin,
                &cloth,
                &look,
                &mut meshes,
                IVec2::ZERO,
            );
        });
    app.world_mut().flush();
    assert!(squares.seen.values().flatten().count() <= NEW_A_FRAME);

    // people system: missing resources early return, !here altitude syncs existing Beach.
    app.insert_resource(cloth);
    app.add_systems(Update, people);
    app.update();
    let beach_ent = app
        .world_mut()
        .spawn((Beach(DVec3::new(10.0, 2.0, 5.0)), Transform::default()))
        .id();
    app.insert_resource(SettlementTiles::default());
    app.insert_resource(PlantView {
        grid: grid.clone(),
        camera_local_m: DVec3::new(0.0, ACTIVE_HEIGHT_M + 50.0, 0.0),
        heading: DVec2::NEG_Y,
        settings: LodSettings::region(),
    });
    app.update();
    assert_eq!(
        app.world().get::<Transform>(beach_ent).unwrap().translation,
        origin.to_render(DVec3::new(10.0, 2.0, 5.0))
    );
}

#[test]
fn the_nearest_squares_come_first() {
    let at = IVec2::new(4, -9);
    let all = round(at);
    assert_eq!(all[0], at);
    assert_eq!(all.len(), (2 * REACH_CELLS as usize + 1).pow(2));
}

#[test]
fn volleyball_courts_sit_clear_on_warm_modern_beaches() {
    let grid = beach(RIO.0, RIO.1, RIO.2);
    let parties = crowd_with(&grid, 100.0, true);
    let courts: Vec<_> = parties.iter().filter_map(|p| p.volleyball).collect();
    assert!(
        !courts.is_empty(),
        "expected at least one court on Rio sand"
    );
    for party in &parties {
        let Some(court) = party.volleyball else {
            continue;
        };
        for b in &party.bathers {
            let world_xz = party.at.xz() + b.at.as_dvec3().xz();
            assert!(
                !court.covers(world_xz, 10.0, 6.0),
                "bather at {world_xz} overlaps court at {}",
                court.world_xz
            );
        }
        for prop in &party.props {
            let world_xz = party.at.xz() + prop.at.as_dvec3().xz();
            assert!(
                !court.covers(world_xz, 10.0, 6.0),
                "prop {:?} at {world_xz} overlaps court at {}",
                prop.what,
                court.world_xz
            );
        }
    }
    let pre_1930 = crowd_with(&grid, 100.0, false);
    assert!(pre_1930.iter().all(|p| p.volleyball.is_none()));
}

#[test]
fn volleyball_players_spawn_move_sound_and_despawn() {
    use bevy::MinimalPlugins;
    use bevy::app::{App, Update};
    use bevy::asset::AssetPlugin;
    use bevy::camera::visibility::VisibilityPlugin;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;
    use timefly_shell::audio::{Cue, SoundAt};

    let grid = Arc::new(beach(RIO.0, RIO.1, RIO.2));
    let parties = crowd_with(&grid, 100.0, true);
    let party = parties
        .iter()
        .find(|p| p.volleyball.is_some())
        .expect("a party with a volleyball court");
    let court = party.volleyball.unwrap();

    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        TransformPlugin,
        VisibilityPlugin,
    ))
    .init_asset::<Mesh>()
    .init_asset::<StandardMaterial>()
    .init_asset::<Image>()
    .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
    .add_message::<SoundAt>()
    .insert_resource(RenderOrigin::default())
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        20,
    )))
    .add_systems(Startup, (setup, volleyball::setup))
    .add_systems(
        Update,
        (volleyball::come_and_go, volleyball::play, volleyball::sound).chain(),
    );

    let look_from = |app: &mut App, dist: f64| {
        app.insert_resource(PlantView {
            grid: grid.clone(),
            settings: LodSettings::region(),
            camera_local_m: DVec3::new(court.world_xz.x + dist, 8.0, court.world_xz.y),
            heading: DVec2::X,
        });
    };
    look_from(&mut app, 400.0);
    app.update();

    let origin = *app.world().resource::<RenderOrigin>();
    app.world_mut()
        .resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            let cloth = Cloth(world.resource::<Cloth>().0.clone());
            let look = world.resource::<volleyball::VolleyballLook>().clone();
            let mut commands = world.commands();
            spawn_party(
                &mut commands,
                &grid,
                &origin,
                &cloth,
                &look,
                &mut meshes,
                party,
            );
        });
    app.world_mut().flush();
    app.update();

    let active = |app: &mut App| {
        let world = app.world_mut();
        let mut q = world.query::<&volleyball::VolleyballCourt>();
        volleyball::active_count(&q.query(world))
    };
    assert_eq!(active(&mut app), 0);

    look_from(&mut app, 40.0);
    app.update();
    assert_eq!(active(&mut app), 1);

    let mut heard = 0usize;
    let mut ball_positions = Vec::new();
    for _ in 0..100 {
        app.update();
        let world = app.world_mut();
        let mut sounds = world.resource_mut::<Messages<SoundAt>>();
        for s in sounds.drain() {
            assert_eq!(s.voice.cue, Cue::VolleyballHit);
            let off = s.at_m.xz() - court.world_xz;
            assert!(off.length() < 12.0, "sound too far from court: {off}");
            heard += 1;
        }
        let mut q = world.query::<&volleyball::VolleyballCourt>();
        for c in q.iter(world) {
            if let Some(d) = &c.drawn
                && let Some(t) = world.get::<Transform>(d.ball)
            {
                ball_positions.push(t.translation);
            }
        }
    }
    assert!(heard >= 1, "expected at least one volleyball hit sound");
    let min_x = ball_positions
        .iter()
        .map(|p| p.x)
        .fold(f32::INFINITY, f32::min);
    let max_x = ball_positions
        .iter()
        .map(|p| p.x)
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(max_x - min_x > 2.0, "ball barely moved: {min_x}..{max_x}");

    look_from(&mut app, 400.0);
    app.update();
    assert_eq!(active(&mut app), 0);
}
