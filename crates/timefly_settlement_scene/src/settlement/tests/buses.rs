use std::sync::Arc;
use std::time::Duration;

use bevy::math::DVec2;
use bevy::time::TimeUpdateStrategy;
use timefly_core::deep_time::PRESENT_YEAR_CE;
use timefly_core::discoveries::Find;
use timefly_core::terrain::LodSettings;
use timefly_core::transport::buses::Town;
use timefly_core::transport::buses::cars::Car;
use timefly_core::transport::buses::carts::Cart;
use timefly_core::transport::buses::laid::Way;
use timefly_core::transport::buses::trikes::{Hue, Trike};
use timefly_settlement::ranking::Ranking;
use timefly_settlement::roads::freeway::Span;
use timefly_settlement::street_detail::Piece;
use timefly_settlement::survey::{CHUNK_M, Chunk};

use super::*;
use crate::application::flight::FlyState;
use crate::scatter::ScatterAnchor;
use crate::scene::obstacles::mobile::{self, Body, Mobile, TrackOrigin};
use crate::settlement::scene_tests;
use crate::settlement::street_detail;
use crate::settlement::tiles::{SettlementTileKey, ShownTile, TileLayout};
use crate::spotting::Spottable;

const ROAD_M: f32 = 3.0;
/// How far out the made-up town goes, in chunks.
const TOWN: i32 = 3;

/// The traffic lights along the streets about the region's centre.
fn lights(basis: &FrameBasis, lat: f64, lon: f64) -> Vec<DVec2> {
    let net = Town::at(lat, lon).unwrap().streets();
    let mut out = Vec::new();
    for run in net.near(lat, lon, 900.0) {
        let path = net.path(run, basis).unwrap_or_default();
        for mut left in net.lights(run) {
            for ends in path.windows(2) {
                let length = ends[0].distance(ends[1]);
                if left <= length {
                    out.push(ends[0].lerp(ends[1], left / length.max(0.01)));
                    break;
                }
                left -= length;
            }
        }
    }
    out
}

/// Ground paved all over, with a signal at every light, as settlement tiles.
fn town(app: &mut App, basis: &FrameBasis, lat: f64, lon: f64) {
    let lights = lights(basis, lat, lon);
    assert!(lights.len() > 20);
    let mut layouts: HashMap<SettlementTileKey, TileLayout> = HashMap::new();
    for cx in -TOWN..TOWN {
        for cz in -TOWN..TOWN {
            let low = IVec2::new(cx, cz).as_dvec2() * CHUNK_M;
            let (a, side) = (low.as_vec2(), CHUNK_M as f32);
            let corner = |x: f32, z: f32| Vec3::new(a.x + x * side, ROAD_M, a.y + z * side);
            let paved = [(0., 0.), (1., 0.), (1., 1.), (0., 1.)].map(|(x, z)| corner(x, z));
            let here = |p: &&DVec2| p.cmpge(low).all() && p.cmplt(low + CHUNK_M).all();
            let street = lights.iter().filter(here).map(|p| Piece::Signal {
                at: Vec3::new(p.x as f32, ROAD_M, p.y as f32),
                arm: 0.0,
                reach: 0.0,
                faces: vec![0.0, 1.6],
                pedestrian: vec![],
                style: default(),
            });
            let chunk = Chunk {
                freeways: vec![Span::ordinary(paved, [50; 3], None)],
                street: street.collect(),
                ..default()
            };
            let layout = layouts
                .entry(SettlementTileKey::containing(low + CHUNK_M / 2.0))
                .or_default();
            Arc::make_mut(&mut layout.survey.chunks).insert((cx, cz), chunk);
        }
    }
    show(app, layouts);
}

fn show(app: &mut App, layouts: HashMap<SettlementTileKey, TileLayout>) {
    for (key, layout) in layouts {
        let entity = app
            .world_mut()
            .spawn((Transform::default(), Visibility::default()));
        let tile = ShownTile {
            key,
            max_height_m: 0.0,
            kite_roofs: default(),
            pens: default(),
            layout: Arc::new(layout),
            field: default(),
            ranking: Ranking::of(&[], DVec3::ZERO),
            obstacles: Arc::from([]),
            entity: entity.id(),
            full: Vec::new(),
            block: Vec::new(),
            block_hidden: Vec::new(),
            occupied_slots: 0,
        };
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.insert(key, tile);
    }
}

/// A paved town about Oxford Circus in `year`, with the fly in its middle.
fn london_app(year: i32) -> App {
    app_at(51.5155, -0.1417, year)
}

fn app_at(lat: f64, lon: f64, year: i32) -> App {
    let (mut app, basis) = bare_app(lat, lon, year);
    town(&mut app, &basis, lat, lon);
    app
}

/// A town with no table of its streets: blocks 100 m a side, whose streets are drawn, or are only
/// painted on the ground.
fn blocks_app((lat, lon): (f64, f64), year: i32, painted: bool) -> App {
    let (mut app, _) = bare_app(lat, lon, year);
    lay_blocks(&mut app, painted);
    app
}

fn lay_blocks(app: &mut App, painted: bool) {
    const BLOCK_M: f64 = 100.0;
    const BLOCKS: i32 = 9;
    let mut layouts: HashMap<SettlementTileKey, TileLayout> = HashMap::new();
    let mut lay = |a: IVec2, b: IVec2| {
        let ends = [a, b].map(|p| p.as_dvec2() * BLOCK_M);
        let key = SettlementTileKey::containing((ends[0] + ends[1]) / 2.0);
        let survey = &mut layouts.entry(key).or_default().survey;
        Arc::make_mut(&mut survey.ways).push(Way {
            ends,
            half_m: 4.0,
            one_way: false,
            painted,
        });
        if painted {
            return;
        }
        let (middle, half) = ((ends[0] + ends[1]) / 2.0, (ends[1] - ends[0]) / 2.0);
        let (long, wide) = (half + half.normalize() * 4.0, half.perp().normalize() * 4.0);
        let corners = [-long - wide, long - wide, long + wide, -long + wide];
        let paved = corners.map(|c| (middle + c).as_vec2().extend(ROAD_M).xzy());
        let cell = (middle / CHUNK_M).floor().as_ivec2();
        let chunks = Arc::make_mut(&mut survey.chunks);
        let chunk = chunks.entry((cell.x, cell.y)).or_default();
        chunk.freeways.push(Span::ordinary(paved, [50; 3], None));
    };
    for x in -BLOCKS..=BLOCKS {
        for z in -BLOCKS..=BLOCKS {
            let here = IVec2::new(x, z);
            for next in [here + IVec2::X, here + IVec2::Y] {
                if next.max_element() <= BLOCKS {
                    lay(here, next);
                }
            }
        }
    }
    show(app, layouts);
}

fn bare_app(lat: f64, lon: f64, year: i32) -> (App, FrameBasis) {
    app_on_ground(lat, lon, year, ROAD_M)
}

fn app_on_ground(lat: f64, lon: f64, year: i32, ground_m: f32) -> (App, FrameBasis) {
    let grid = scene_tests::region(lat, lon, year, |_, _| ground_m);
    let mut app = scene_tests::scene_app(&grid);
    app.init_resource::<SettlementTiles>()
        .init_resource::<Buses>()
        .init_resource::<Cyclists>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(FlyState {
            pos_m: DVec3::Y * 30.0,
            ..default()
        })
        .init_resource::<Mobile>()
        .add_systems(Update, (drive, spin, mobile::collect).chain())
        .init_resource::<super::super::kiosks::KioskScreens>()
        .add_systems(Update, street_detail::draw.after(drive));
    let basis = grid.spec.frame().basis();
    app.world_mut().insert_resource(crate::scene::PlantView {
        grid,
        settings: LodSettings::region(),
        camera_local_m: DVec3::Y * 30.0,
        heading: DVec2::X,
    });
    (app, basis)
}

fn count<C: Component>(app: &mut App) -> usize {
    let mut all = app.world_mut().query::<&C>();
    all.iter(app.world()).count()
}

fn fly_to(app: &mut App, pos_m: DVec3) {
    app.world_mut().resource_mut::<FlyState>().pos_m = pos_m;
}

fn present() -> i32 {
    PRESENT_YEAR_CE
}

#[test]
fn buses_drive_the_drawn_roads_and_leave_when_the_fly_climbs_away() {
    let mut app = london_app(present());
    let mut far = 0.0_f32;
    let mut before = HashMap::new();
    let mut solid = Vec::new();
    for _ in 0..1_200 {
        app.update();
        solid.extend(scene_tests::moving_box_feet(app.world().resource()));
        let mut bodies = app
            .world_mut()
            .query::<(Entity, &Transform, &TrackOrigin, &Body)>();
        for (e, at, origin, body) in bodies.iter(app.world()) {
            assert!((at.translation.y - ROAD_M).abs() < 0.01, "{at:?}");
            assert!((at.right().y).abs() < 0.01, "{at:?}");
            assert!(origin.0.length() < 1_000.0);
            assert_eq!(body.parts.len(), 1);
            let start = *before.entry(e).or_insert(at.translation);
            far = far.max(at.translation.distance(start));
        }
    }
    let on = count::<Body>(&mut app);
    assert!(on > 8, "{on}");
    assert_eq!(count::<ScatterAnchor>(&mut app), on);
    assert_eq!(count::<SoundLoop>(&mut app), HEARD);
    assert!(far > 100.0, "{far}");
    // What the fly bumps into stands on the road.
    assert!(!solid.is_empty());
    for foot in solid {
        assert!((ROAD_M - 0.2..ROAD_M + 1.0).contains(&foot), "{foot}");
    }

    fly_to(&mut app, DVec3::Y * (CEILING_M + 10.0));
    app.update();
    assert_eq!(count::<Body>(&mut app), 0);
    assert_eq!(count::<ScatterAnchor>(&mut app), 0);
    // And they come back.
    fly_to(&mut app, DVec3::Y * 30.0);
    for _ in 0..100 {
        app.update();
    }
    assert!(count::<Body>(&mut app) > 5);
}

#[test]
fn no_bus_drives_off_the_roads() {
    let mut app = london_app(present());
    app.world_mut()
        .resource_mut::<SettlementTiles>()
        .shown
        .clear();
    for _ in 0..40 {
        app.update();
    }
    assert_eq!(count::<Body>(&mut app), 0);
}

/// How many of each find are about.
fn found(app: &mut App) -> HashMap<Find, usize> {
    let mut all = app.world_mut().query::<&Spottable>();
    let mut found = HashMap::new();
    for spottable in all.iter(app.world()) {
        *found.entry(spottable.find).or_default() += 1;
    }
    found
}

#[test]
fn every_age_has_its_own_buses_and_changes_the_signals_drawn() {
    for (year, kinds) in [
        (1950, &[Kind::Rt][..]),
        (1991, &[Kind::Routemaster, Kind::Metrobus]),
    ] {
        let mut app = london_app(year);
        for _ in 0..400 {
            app.update();
        }
        let found = found(&mut app);
        let all: usize = found.values().sum();
        assert!(all > 8, "{year}: {found:?}");
        for find in found.keys() {
            assert!(kinds.iter().any(|k| Find::bus(*k) == *find), "{year}");
        }
        assert_eq!(count::<Body>(&mut app), all);
        let lights = app.world().resource::<Buses>().lights();
        assert!(lights.unwrap().changes > 0, "{year}");
    }
}

#[test]
fn karachis_minibuses_play_their_songs_as_they_race_by() {
    for year in [1991, present()] {
        let mut app = app_at(24.861, 67.018, year);
        let (mut coming, mut going) = (0, 0);
        for _ in 0..1_200 {
            app.update();
            let mut sounds = app.world_mut().query::<(&SoundLoop, Has<Body>)>();
            for (sound, on_body) in sounds.iter(app.world()) {
                assert_eq!(sound.voice.cue == Cue::FilmSong, on_body);
                coming += usize::from(on_body && sound.voice.rate > 1.01);
                going += usize::from(on_body && sound.voice.rate < 0.99);
            }
        }
        assert!(coming > 20 && going > 20, "{year}: {coming} {going}");
        let found = found(&mut app);
        assert!(found[&Find::bus(Kind::Minibus)] > 4, "{year}: {found:?}");
        let auto = Find::bus(Kind::Trike(Trike::Auto, Hue::Any));
        assert!(found[&auto] > 3, "{year}: {found:?}");
        // An engine and a song each, for the nearest.
        assert_eq!(count::<SoundLoop>(&mut app), 2 * HEARD);
    }
    // The minibuses before them were plain vans.
    let mut app = app_at(24.861, 67.018, 1974);
    for _ in 0..40 {
        app.update();
    }
    assert!(!found(&mut app).contains_key(&Find::bus(Kind::Minibus)));
}

#[test]
fn three_wheelers_putter_through_the_towns_that_have_them() {
    const DELHI: (f64, f64) = (28.65, 77.22);
    const BANGKOK: (f64, f64) = (13.75, 100.5);
    const MANILA: (f64, f64) = (14.6, 120.98);
    let towns = [
        (DELHI, present(), Trike::Auto),
        (BANGKOK, 1991, Trike::TukTuk),
        (MANILA, 1974, Trike::Tricycle),
    ];
    for (at, year, trike) in towns {
        let mut app = blocks_app(at, year, false);
        let found = carts(&mut app);
        let find = Find::bus(Kind::Trike(trike, Hue::Any));
        assert!(found[&find] > 5, "{year}: {found:?}");
        let mut sounds = app.world_mut().query::<&SoundLoop>();
        let heard: Vec<Cue> = sounds.iter(app.world()).map(|s| s.voice.cue).collect();
        assert!(!heard.is_empty() && heard.len() <= HEARD, "{heard:?}");
        assert!(heard.iter().all(|c| *c == Cue::TukTuk), "{heard:?}");
    }
    // Bangkok's streets had none before the 1960s, only what people pulled and pedalled.
    let mut app = blocks_app(BANGKOK, 1929, false);
    for _ in 0..100 {
        app.update();
    }
    assert_eq!(count::<Body>(&mut app), 0);
}

#[test]
fn an_ambulance_on_a_call_flashes_and_wails() {
    for (year, kind) in [(1991, Kind::NycEms), (present(), Kind::Fdny)] {
        let mut app = app_at(40.757, -73.985, year);
        let (mut turns, mut calls, mut quiet) = ([0; 2], 0, 0);
        for _ in 0..1_200 {
            app.update();
            let buses = app.world().resource::<Buses>();
            let Some(local) = &buses.local else { continue };
            let ambulances = |b: &&Bus| b.kind.is_ambulance();
            for bus in local.fleet.buses.iter().filter(ambulances) {
                assert_eq!(bus.kind, kind);
                let drawn = &local.drawn[&bus.id];
                let lit = |turn: bool| {
                    let mut lamps = drawn.lamps.all.iter().filter(|(_, t)| *t == turn);
                    lamps.all(|(lamp, _)| {
                        app.world().get::<Visibility>(*lamp) == Some(&Visibility::Inherited)
                    })
                };
                let siren = app.world().get::<SoundLoop>(drawn.body);
                assert_eq!(siren.is_some(), bus.on_call());
                assert!(siren.is_none_or(|s| s.voice.cue == Cue::Siren));
                assert!(drawn.lamps.all.len() > 1);
                assert_eq!(lit(false) ^ lit(true), bus.on_call());
                if bus.on_call() {
                    calls += 1;
                    turns[usize::from(lit(true))] += 1;
                } else {
                    quiet += 1;
                }
            }
        }
        println!("{year}: {turns:?} {calls} {quiet}");
        assert!(turns[0] > 50 && turns[1] > 50, "{year}: {turns:?}");
    }
}

#[test]
fn new_yorks_cabs_are_those_of_the_year() {
    for (year, cars) in [
        (1929, &[Car::ModelK][..]),
        (1950, &[Car::CheckerA4]),
        (1974, &[Car::Marathon]),
        (1991, &[Car::Caprice]),
        (present(), &[Car::Suv, Car::Minivan]),
    ] {
        let mut app = app_at(40.757, -73.985, year);
        for _ in 0..400 {
            app.update();
        }
        let found = found(&mut app);
        let cabs = |c: &Car| found.get(&Find::bus(Kind::Car(*c))).copied();
        let ours: usize = cars.iter().filter_map(cabs).sum();
        assert!(ours > 10, "{year}: {found:?}");
        let theirs: usize = Car::ALL.iter().filter_map(cabs).sum();
        assert_eq!(ours, theirs, "{year}: {found:?}");
        let mut sounds = app.world_mut().query::<&SoundLoop>();
        let engine = |s: &SoundLoop| s.voice.cue == Cue::DieselTrain;
        assert!(sounds.iter(app.world()).any(engine), "{year}");
    }
}

#[test]
fn cars_drive_themselves_about_phoenix_under_lidars_that_turn() {
    const PHOENIX: (f64, f64) = (33.448, -112.074);
    let mut app = blocks_app(PHOENIX, present(), false);
    let mut turns = std::collections::HashSet::new();
    for _ in 0..400 {
        app.update();
        let mut lidars = app.world_mut().query::<(&Spins, &Transform)>();
        for (_, at) in lidars.iter(app.world()) {
            assert!(at.translation.y > 1.5, "{at:?}");
            assert!((at.up().y - 1.0).abs() < 1e-5, "{at:?}");
            turns.insert((at.rotation.to_euler(EulerRot::YXZ).0 * 4.0) as i32);
        }
    }
    assert!(turns.len() > 15, "{turns:?}");
    let found = found(&mut app);
    let robots = |c: &Car| found.get(&Find::bus(Kind::Car(*c))).copied();
    let cars: usize = [Car::Robotaxi, Car::RobotaxiVan]
        .iter()
        .filter_map(robots)
        .sum();
    assert!(
        cars > 6 && cars == found.values().sum::<usize>(),
        "{found:?}"
    );
    assert_eq!(count::<Spins>(&mut app), cars);
    let mut sounds = app.world_mut().query::<&SoundLoop>();
    let hums = |s: &SoundLoop| s.voice.cue == Cue::ElectricTrain;
    assert!(sounds.iter(app.world()).all(hums));
    // They came long after 1991.
    let mut app = blocks_app(PHOENIX, 1991, false);
    for _ in 0..100 {
        app.update();
    }
    assert_eq!(count::<Body>(&mut app), 0);
}

#[test]
fn horses_step_and_wheels_roll_as_a_horse_bus_goes() {
    let mut app = london_app(1900);
    let mut gaits = std::collections::HashSet::new();
    let mut turns = std::collections::HashSet::new();
    let mut heard = false;
    for _ in 0..600 {
        app.update();
        let buses = app.world().resource::<Buses>();
        let teams = buses.local.iter().flat_map(|l| l.drawn.values());
        let Some(team) = teams.filter_map(|d| d.team.as_ref()).next() else {
            continue;
        };
        gaits.insert(team.gait);
        let wheel = app.world().get::<Transform>(team.back).unwrap();
        turns.insert((wheel.rotation.to_axis_angle().1 * 10.0) as i32);
        let mut sounds = app.world_mut().query::<&SoundLoop>();
        heard |= sounds
            .iter(app.world())
            .all(|s| s.voice.cue == Cue::HorseTeam)
            && sounds.iter(app.world()).count() > 0;
    }
    assert!(gaits.len() > 7 && turns.len() > 15, "{gaits:?} {turns:?}");
    assert!(heard);
    // Cabs and drays go among the buses.
    let found = found(&mut app);
    let all: usize = found.values().sum();
    assert!(found[&Find::bus(Kind::GardenSeat)] > 4, "{found:?}");
    assert!(found.contains_key(&Find::bus(Kind::Cart(Cart::Hansom))));
    // The horses are solid as well as what they draw.
    assert_eq!(count::<Body>(&mut app), 2 * all);
}

/// Has a town's carts drive for a minute, and gives how many of each there are.
fn carts(app: &mut App) -> HashMap<Find, usize> {
    let mut before = HashMap::new();
    let mut far = 0.0_f32;
    for _ in 0..1_200 {
        app.update();
        let mut bodies = app.world_mut().query::<(Entity, &Transform, &Body)>();
        for (e, at, _) in bodies.iter(app.world()) {
            let start = *before.entry(e).or_insert(at.translation);
            assert!((at.translation.y - start.y).abs() < 0.01, "{at:?}");
            far = far.max(at.translation.distance(start));
        }
    }
    assert!(far > 40.0, "{far}");
    found(app)
}

#[test]
fn carts_drive_the_streets_that_the_tiles_lay_out() {
    const PARIS: (f64, f64) = (48.86, 2.35);
    for (year, painted, kind) in [(1857, false, Cart::Cab), (1728, true, Cart::FarmWagon)] {
        let mut app = blocks_app(PARIS, year, painted);
        let found = carts(&mut app);
        let all: usize = found.values().sum();
        assert!(all > 6, "{year}: {found:?}");
        assert!(found.contains_key(&Find::bus(Kind::Cart(kind))), "{year}");
        // They stay on the way as other tiles come, and leave with the streets.
        let ids = |app: &App| -> std::collections::HashSet<u32> {
            let buses = app.world().resource::<Buses>();
            buses.poses().map(|(id, _)| id).collect()
        };
        let before = ids(&app);
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown_revision += 1;
        app.update();
        assert!(ids(&app).intersection(&before).count() + 1 >= before.len());
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.clear();
        tiles.shown_revision += 1;
        app.update();
        assert_eq!(count::<Body>(&mut app), 0);
    }
    // Paris had none before the horse collar, and has none today.
    for year in [500, 1991] {
        let mut app = blocks_app(PARIS, year, false);
        for _ in 0..100 {
            app.update();
        }
        assert_eq!(count::<Body>(&mut app), 0, "{year}");
    }
}

/// San José's ox carts were missing: the town lies higher than the fly may be over the ground.
#[test]
fn carts_drive_in_a_town_high_in_the_mountains() {
    const GROUND_M: f32 = 1_140.0;
    let (mut app, _) = app_on_ground(9.9333, -84.0833, 1929, GROUND_M);
    lay_blocks(&mut app, true);
    let on = |app: &mut App, over_m: f64| {
        fly_to(app, DVec3::Y * (f64::from(GROUND_M) + over_m));
        for _ in 0..100 {
            app.update();
        }
        count::<Body>(app)
    };
    assert!(on(&mut app, 30.0) > 2);
    // The fly bumps into them up there, not far below at the height of the sea.
    let (_, cart) = app.world().resource::<Buses>().poses().next().unwrap();
    fly_to(&mut app, cart.at + DVec3::Y * 5.0);
    app.update();
    let solid = scene_tests::moving_box_feet(app.world().resource());
    assert!(!solid.is_empty());
    for foot in solid {
        assert!((GROUND_M - 0.2..GROUND_M + 1.0).contains(&foot), "{foot}");
    }
    assert_eq!(on(&mut app, CEILING_M + 10.0), 0);
}

#[test]
fn the_rows_of_a_long_team_follow_one_another() {
    let mut app = blocks_app((39.95, -75.16), 1776, false);
    let found = carts(&mut app);
    assert!(found.contains_key(&Find::bus(Kind::Cart(Cart::Conestoga))));
    let buses = app.world().resource::<Buses>();
    let local = buses.local.as_ref().unwrap();
    let mut longest = 0;
    for bus in &local.fleet.buses {
        let team = local.drawn[&bus.id].team.as_ref().unwrap();
        let rows = usize::from(bus.kind.team().unwrap().rows);
        assert_eq!(team.rows.len(), rows);
        longest = longest.max(rows);
        let at = |row: usize| {
            let row = app.world().get::<Transform>(team.rows[row].root);
            row.unwrap().translation
        };
        for k in 1..rows {
            // No row overtakes the next, though they bend round a corner.
            let apart = at(k).distance(at(k - 1));
            assert!((2.0..3.0).contains(&apart), "{apart}");
        }
    }
    assert!(longest > 1);
}

#[test]
fn an_engine_never_stops_and_hooves_do() {
    for kind in Kind::every() {
        assert_eq!(voice(kind, 0.0).is_none(), kind.is_drawn());
        let going = voice(kind, 3.0).unwrap();
        let hooves = matches!(going.cue, Cue::HorseTeam | Cue::OxCart);
        assert_eq!(hooves, kind.is_drawn());
        assert!(voice(kind, 3.5).unwrap().rate > going.rate);
    }
}

#[test]
fn the_lamps_change_as_the_buses_come_to_them() {
    let mut app = london_app(present());
    // The meshes of the lit lamps, which are made anew only where a light changes.
    let lamps = |app: &mut App| {
        let mut all = app
            .world_mut()
            .query_filtered::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>), Without<Body>>();
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        let green = |m: &StandardMaterial| {
            let c = m.base_color.to_srgba();
            c.green > 0.7 && c.red < 0.3
        };
        let mut found: Vec<_> = all
            .iter(app.world())
            .filter(|(_, m)| materials.get(&m.0).is_some_and(green))
            .map(|(mesh, _)| mesh.0.id())
            .collect();
        found.sort();
        found
    };
    let changes = |app: &App| {
        let buses = app.world().resource::<Buses>();
        buses.lights().map_or(0, |l| l.changes)
    };
    for _ in 0..200 {
        app.update();
    }
    let (mut redrawn, mut quiet) = (0, 0);
    let mut before = (changes(&app), lamps(&mut app));
    for _ in 0..1_200 {
        app.update();
        let now = (changes(&app), lamps(&mut app));
        if now.0 == before.0 {
            quiet += 1;
            assert_eq!(now.1, before.1, "drawn anew for nothing");
        } else {
            redrawn += usize::from(now.1 != before.1);
        }
        before = now;
    }
    assert!(redrawn > 5 && quiet > 500, "{redrawn} {quiet}");
}
