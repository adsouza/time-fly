//! The homes of a town, headless.

use super::*;
use crate::fly_camera::FlyState;
use crate::region::ActiveRegion;
use crate::settlement::material::SettlementMaterial;
use crate::settlement::scene_tests::region;
use crate::settlement::{SettlementSettings, add_headless_settlement_systems};
use bevy::asset::AssetPlugin;
use bevy::camera::visibility::SetViewVisibility;
use std::time::Duration;

/// Paris's outskirts in 1776, on flat ground 40 m up, with the fly at `at`.
fn town(at: DVec3) -> App {
    place(at, (48.8566, 2.3522, 1776))
}

/// The country at a latitude and longitude in a year, as [`town`].
fn place(at: DVec3, (lat, lon, year): (f64, f64, i32)) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<SettlementMaterial>();
    add_headless_settlement_systems(&mut app);
    app.insert_resource(SettlementSettings {
        budgeted: Some(Duration::from_secs(600)),
        block_crowds: false,
        ..default()
    })
    .init_resource::<crate::render_origin::RenderOrigin>()
    .insert_resource(FlyState {
        pos_m: at,
        ..default()
    })
    .add_plugins(HomesPlugin);
    let grid = region(lat, lon, year, |_, _| 40.0);
    app.insert_resource(PlantView {
        grid,
        settings: LodSettings::region(),
        camera_local_m: at,
        heading: DVec2::Y,
    });
    app
}

fn move_to(app: &mut App, at: DVec3) {
    app.world_mut().resource_mut::<FlyState>().pos_m = at;
    app.world_mut().resource_mut::<PlantView>().camera_local_m = at;
}

fn run_until(app: &mut App, done: impl Fn(&World) -> bool) -> bool {
    (0..800).any(|_| {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
        done(app.world())
    })
}

fn meets(world: &World, p: DVec3) -> bool {
    world
        .resource::<BoxObstacles>()
        .iter()
        .any(|o| o.holds(p, 0.1))
}

#[test]
fn homes_open_by_the_fly_and_shut_behind_it() {
    let mut app = town(DVec3::new(0.0, 48.0, 0.0));
    let open = |w: &World| w.resource::<Homes>().open.len();
    assert!(run_until(&mut app, |w| open(w) >= 3), "no homes opened");
    let world = app.world();
    let homes = world.resource::<Homes>();
    let rooms = homes.open.values().map(|h| h.rooms.len()).sum::<usize>();
    assert_eq!(world.resource::<Underground>().homes.0.len(), rooms);
    let tiles = world.resource::<SettlementTiles>();
    let mut middles = Vec::new();
    for (key, home) in &homes.open {
        let drawn = drawn_as(tiles, *key).expect("drawn in full");
        let Drawn::Built { cut, .. } = &home.drawn else {
            panic!("a mapped house in 1776");
        };
        assert_eq!(world.get::<Mesh3d>(drawn).unwrap().0, *cut);
        for r in &home.rooms {
            middles.push((r.ends[0] + r.ends[1]) / 2.0 + DVec3::Y * (r.height_m - 0.4));
        }
    }
    // Of those with a fire, all that isn't seen through is painted in its light.
    let mut fires = 0;
    for home in homes.open.values() {
        let own = world.get::<Children>(home.root).unwrap();
        let has = |e: &Entity| world.get::<fires::Burning>(*e).is_some();
        let lit = |e: &&Entity| {
            world
                .get::<MeshMaterial3d<FirelightMaterial>>(**e)
                .is_some()
        };
        let fire = own.iter().any(|e| has(&e));
        assert_eq!(own.iter().filter(|e| lit(&e)).count() > 3, fire);
        fires += usize::from(fire);
    }
    assert!(fires > 0, "no fire in a town of 1776");
    // High in a room there is air, where the building's own boxes left none.
    let free = middles.iter().filter(|p| !meets(world, **p)).count();
    assert!(
        free * 10 >= middles.len() * 9,
        "{free} of {}",
        middles.len()
    );
    let at_home = |p: &DVec3| Underground::at_home(world.get_resource(), *p);
    assert!(middles.iter().all(at_home));
    assert!(!at_home(&DVec3::new(0.0, 90.0, 0.0)));

    // Far off they are shut, and the buildings as they were.
    move_to(&mut app, DVec3::new(0.0, 400.0, 0.0));
    app.update();
    app.update();
    let world = app.world();
    assert_eq!(open(world), 0);
    assert!(world.resource::<Underground>().homes.0.is_empty());
    assert!(middles.iter().all(|p| meets(world, *p)));
}

/// Those who are in move while they are seen, and all of it goes with the region.
#[test]
fn a_home_goes_with_its_region() {
    let mut app = town(DVec3::new(0.0, 48.0, 0.0));
    let count = |w: &World| {
        let homes = w.resource::<Homes>().open.values();
        homes
            .filter_map(|h| w.get::<HomeRooms>(h.root))
            .map(|r| r.people.len())
            .sum::<usize>()
    };
    assert!(run_until(&mut app, |w| count(w) >= 2), "nobody at home");
    let world = app.world_mut();
    let mut all = world.query::<(Entity, &people::AtHome)>();
    let there: Vec<Entity> = all.iter(world).map(|(e, _)| e).collect();
    assert_eq!(there.len(), count(world));
    let parts = |w: &World, one: Entity| -> Vec<Transform> {
        let children = w.get::<Children>(one).unwrap();
        children.iter().map(|c| *w.get(c).unwrap()).collect()
    };
    let was: Vec<_> = there.iter().map(|e| parts(world, *e)).collect();
    // Nothing is seen without a camera.
    for e in &there[1..] {
        world.get_mut::<ViewVisibility>(*e).unwrap().set_visible();
    }
    let time = world.resource_mut::<Time<Virtual>>();
    time.into_inner().advance_by(Duration::from_millis(1300));
    world.run_system_cached(people::live).unwrap();
    for (k, (e, was)) in there.iter().zip(was).enumerate() {
        assert_eq!(parts(world, *e) != was, k > 0);
    }

    world.remove_resource::<PlantView>();
    world.remove_resource::<ActiveRegion>();
    app.update();
    app.update();
    let world = app.world_mut();
    assert!(world.resource::<Homes>().open.is_empty());
    assert!(world.resource::<Underground>().homes.0.is_empty());
    let mut roots = world.query::<&ScatterAnchor>();
    assert_eq!(roots.iter(world).count(), 0);
    assert_eq!(all.iter(world).count(), 0);
}

/// Shops of before there was glass stand open to the fly, and are shut and dark behind it.
#[test]
fn the_fly_flies_into_the_shops_of_a_town_without_glass() {
    let middle = DVec3::new(0.0, 48.0, 0.0);
    let mut app = place(middle, (41.8925, 12.4853, 117));
    assert!(run_until(&mut app, |w| {
        w.resource::<SettlementTiles>().settled()
    }));
    // To the nearest shop.
    let shops = crate::settlement::shops::ShopWindow::all(app.world().resource());
    let far = |s: &&crate::settlement::shops::ShopWindow| s.glass.xz().length();
    let nearest = shops.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
    let nearest = *nearest.expect("no shops in Rome");
    move_to(
        &mut app,
        nearest.glass + nearest.front.as_dvec3() * 3.0 + DVec3::Y * 0.5,
    );
    let open = |w: &World| w.resource::<OpenShops>().0.len();
    assert!(run_until(&mut app, |w| open(w) >= 3), "no shops opened");
    let world = app.world();
    let homes = world.resource::<Homes>();
    let mut middles = Vec::new();
    for home in homes.open.values().filter(|h| !h.shops.is_empty()) {
        assert_eq!(home.rooms.len(), home.shops.len());
        for r in &home.rooms {
            middles.push((r.ends[0] + r.ends[1]) / 2.0 + DVec3::Y * (0.72 * r.height_m));
        }
    }
    let free = middles.iter().filter(|p| !meets(world, **p)).count();
    let all = middles.len();
    assert!(free * 10 >= all * 9, "{free} of {all}");
    // The way in from the street is clear.
    let ways: Vec<(DVec3, DVec3)> = {
        let mut rooms = app.world_mut().query::<&HomeRooms>();
        let all = rooms.iter(app.world());
        let shops = all.filter(|h| h.rooms.iter().any(|r| r.0 == Role::Shop));
        shops.flat_map(|h| h.windows.clone()).collect()
    };
    assert_eq!(ways.len(), all);
    let clear = |(out, way): &(DVec3, DVec3)| {
        let out = *way + (*out - *way) * 0.15;
        let inner = *way * 1.2 - out * 0.2;
        let up = DVec3::Y * 0.35;
        (0..=20).all(|k| !meets(app.world(), out.lerp(inner, f64::from(k) / 20.0) + up))
    };
    let through = ways.iter().filter(|w| clear(w)).count();
    assert!(through * 10 >= all * 9, "{through} of {all}");

    move_to(&mut app, middle + DVec3::Y * 400.0);
    app.update();
    app.update();
    assert_eq!(open(app.world()), 0);
    assert!(middles.iter().all(|p| meets(app.world(), *p)));
}

/// A mapped house on empty ground, its walls and slabs drawn by the survey.
fn mapped_house() -> (App, SettlementTileKey) {
    use crate::settlement::{survey, tiles::SettlementTileSystems};
    use timefly_settlement::survey::Solid;
    let mut app = town(DVec3::new(20.0, 46.0, 20.0));
    // Nobody settled in the ice.
    let grid = region(-80.0, 20.0, 1991, |_, _| 40.0);
    app.world_mut().resource_mut::<PlantView>().grid = grid;
    app.init_asset::<crate::landmarks::surface::SurfaceMaterial>();
    assert!(run_until(&mut app, |w| {
        w.resource::<SettlementTiles>()
            .shown
            .contains_key(&SettlementTileKey { ix: 0, iz: 0 })
    }));
    // The first seed with its windows open.
    let seed = (0..).find(|s| pcg(s ^ 0x51a7_33c5).is_multiple_of(ONE_IN));
    let at = |x: f64, z: f64| DVec2::new(30.0 + x, 14.0 + z);
    let ring = [at(0.0, 0.0), at(-2.0, 9.0), at(10.0, 12.0), at(12.0, 3.0)];
    let house = Solid::block_of(ring, 40.0, 6.4, seed.unwrap());
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
    let tile = tiles.shown.get_mut(&key).unwrap();
    let layout = Arc::make_mut(&mut tile.layout);
    let chunks = Arc::make_mut(&mut layout.survey.chunks);
    chunks.entry((0, 0)).or_default().buildings.push(house);
    tiles.shown_revision += 1;
    app.add_systems(PostUpdate, survey::draw.after(SettlementTileSystems));
    (app, key)
}

/// A shop with no glass on the wall of a mapped house, which has no homes to enter then: the fly
/// goes in from the street, and the house is solid beside, over and under the shop's room.
#[test]
fn a_shop_in_a_mapped_house_opens() {
    shop_in_a_mapped_house(true);
}

/// As above for a hall whose walls have no windows.
#[test]
fn a_shop_in_a_mapped_hall_opens() {
    shop_in_a_mapped_house(false);
}

fn shop_in_a_mapped_house(windows: bool) {
    use timefly_wording::shopfronts::{PharmacyEmblem, ShopEra};
    let (mut app, key) = mapped_house();
    let out = DVec2::new(3.0, -12.0).normalize();
    let mid = DVec2::new(36.0, 15.5) + out * 0.04;
    let front = Piece::Shopfront {
        at: Vec3::new(mid.x as f32, 40.05, mid.y as f32),
        facing: (-out.y).atan2(out.x) as f32,
        width: 6.0,
        height: 3.2,
        shop_id: 0,
        lang: None,
        era: ShopEra::Open,
        emblem: PharmacyEmblem::GreenCross,
        wire_to: None,
        patio: false,
    };
    let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
    let tile = tiles.shown.get_mut(&key).unwrap();
    let chunks = Arc::make_mut(&mut Arc::make_mut(&mut tile.layout).survey.chunks);
    let chunk = chunks.entry((0, 0)).or_default();
    chunk.street.push(front);
    if !windows {
        let house = chunk.buildings.pop().unwrap();
        chunk.buildings.push(house.without_windows());
    }
    tiles.shown_revision += 1;
    let open = |w: &World| w.resource::<OpenShops>().0.len();
    assert!(run_until(&mut app, |w| open(w) == 1), "no shop opened");
    let world = app.world();
    let at = |deep: f64, across: f64, up: f64| {
        let p = mid - out * deep + out.perp() * across;
        DVec3::new(p.x, 40.0 + up, p.y)
    };
    let home = world.resource::<Homes>().open.values().next().unwrap();
    assert_eq!((home.rooms.len(), home.shops.len()), (1, 1));
    // In over the counter, and beside it.
    for k in 0..=20 {
        let p = at(-1.0 + 0.15 * f64::from(k), 0.0, 1.9);
        assert!(!meets(world, p), "{p}");
    }
    let beside = |across: f64| (0..=20).any(|k| meets(world, at(0.1 * f64::from(k), across, 1.6)));
    assert!(beside(4.6) && beside(-4.6), "no walls beside it");
    assert!((0..20).any(|k| meets(world, at(1.5, 0.0, 2.2 + 0.1 * f64::from(k)))));
    assert!((0..20).any(|k| meets(world, at(1.5, 0.0, 1.5 - 0.1 * f64::from(k)))));
}

#[test]
fn a_mapped_house_opens_and_shuts() {
    use crate::scene::obstacles::SurveyObstacles;
    let (mut app, _) = mapped_house();
    let open = |w: &World| w.resource::<Homes>().open.len();
    assert!(run_until(&mut app, |w| open(w) == 1), "no home opened");
    let slabs = |app: &mut App| {
        let world = app.world_mut();
        let mut all = world.query::<&SurveyObstacles>();
        all.iter(world).map(|o| o.obstacles.len()).sum::<usize>()
    };
    let hidden = |app: &App| {
        let meshes = app.world().resource::<Assets<Mesh>>();
        let mut all = meshes.iter().filter_map(|(_, m)| m.indices());
        // A hidden wall's six indices are one.
        all.any(|i| {
            let i: Vec<usize> = i.iter().collect();
            i.as_chunks::<6>()
                .0
                .iter()
                .any(|w| w.iter().all(|k| *k == w[0]))
        })
    };
    assert_eq!(slabs(&mut app), 0);
    assert!(hidden(&app));
    let world = app.world();
    let homes = world.resource::<Homes>();
    let home = homes.open.values().next().unwrap();
    let mid = |r: &Room| (r.ends[0] + r.ends[1]) / 2.0 + DVec3::Y * (r.height_m - 0.4);
    let middles: Vec<DVec3> = home.rooms.iter().map(mid).collect();
    assert!(!middles.is_empty());
    let free = middles.iter().filter(|p| !meets(world, **p)).count();
    assert!(
        free * 10 >= middles.len() * 9,
        "{free} of {}",
        middles.len()
    );
    // Its roof and its walls are solid.
    let over = DVec3::new(35.0, 46.35, 20.0);
    assert!(meets(world, over), "no roof");
    let middle = home.stand.foot + DVec3::Y * 3.0;
    let way = home.stand.turn() * DVec3::X;
    let out = (0..200).any(|k| meets(world, middle + way * f64::from(k) * 0.05));
    assert!(out, "no walls");

    move_to(&mut app, DVec3::new(20.0, 200.0, 20.0));
    app.update();
    app.update();
    assert_eq!(open(app.world()), 0);
    assert_eq!(slabs(&mut app), 2);
    assert!(!hidden(&app));
    assert!(middles.iter().all(|p| !meets(app.world(), *p)));
}

/// Tombstone in 1900: its saloon stands open from down the street, and its half doors swing when
/// the fly goes through them.
#[test]
fn a_saloons_half_doors_swing_as_the_fly_goes_through() {
    let mut app = place(DVec3::new(0.0, 60.0, 0.0), (31.71583, -110.06472, 1900));
    let saloon = |w: &World| {
        let homes = w.resource::<Homes>();
        let mut all = homes.open.values().filter(|h| h.opens_m == SALOON_OPEN_M);
        all.next().map(|h| (h.stand, h.rooms[0]))
    };
    assert!(run_until(&mut app, |w| saloon(w).is_some()), "no saloon");
    let (stand, room) = saloon(app.world()).unwrap();
    let at = |z: f32| stand.region(Vec3::new(0.4, 2.0, z));
    // No box stands in the way from the street to the middle of the room, but there is one over
    // the door and beside it.
    let world = app.world();
    let blocked = (0..60)
        .map(|k| at(8.5 - 0.1 * k as f32))
        .find(|p| meets(world, *p));
    assert_eq!(blocked, None);
    assert!(meets(world, stand.region(Vec3::new(0.0, 4.6, 6.4))));
    assert!(meets(world, stand.region(Vec3::new(2.5, 2.0, 6.3))));
    assert!(room.contains(at(3.0)) && !room.contains(at(7.5)));

    let turns = |app: &mut App| {
        let world = app.world_mut();
        let mut doors = world.query::<(&half_doors::HalfDoor, &Transform)>();
        let turned = |t: &Transform| t.rotation.angle_between(Quat::IDENTITY);
        doors
            .iter(world)
            .map(|(_, t)| turned(t))
            .collect::<Vec<f32>>()
    };
    move_to(&mut app, at(8.0));
    app.update();
    let shut = turns(&mut app);
    assert!(
        shut.len() >= 2 && shut.iter().all(|a| *a < 1e-3),
        "{shut:?}"
    );
    let mut widest = 0.0_f32;
    for k in 0..40 {
        move_to(&mut app, at(8.0 - 0.1 * k as f32));
        std::thread::sleep(Duration::from_millis(5));
        app.update();
        widest = turns(&mut app).into_iter().fold(widest, f32::max);
    }
    assert!(widest > 0.6, "{widest}");
    // One that stops in the doorway holds them open, in slow frames too.
    let within = room.ends[1] + (room.ends[0] - room.ends[1]).normalize() * 0.2;
    for p in [at(8.0), within + DVec3::Y * 1.15] {
        for _ in 0..4 {
            move_to(&mut app, p);
            std::thread::sleep(Duration::from_millis(250));
            app.update();
        }
    }
    let held = turns(&mut app);
    assert_eq!(held.iter().filter(|a| **a > 0.15).count(), 2, "{held:?}");
}

/// From the air before each open window of every kind of building the fly gets in: nothing of the
/// building's own boxes is left before one.
#[test]
fn nothing_of_a_building_stands_before_its_open_windows() {
    use timefly_core::settlement::{
        Building as Outline, KitId, MaterialId, OrientedRect, architecture::Design,
    };
    use timefly_settlement::meshes::{form_meshes, regional_index};
    let grid = region(48.8566, 2.3522, 1776, |_, _| 40.0);
    let (forms, flats) = (form_meshes(), balconies::variants().collect::<Vec<_>>());
    let mut stopped = Vec::new();
    let (mut kinds, mut balconied) = (HashSet::new(), 0);
    for (mesh, name) in MESHES.iter().enumerate() {
        let design = Design::ALL
            .iter()
            .find(|d| usize::from(regional_index(**d)) == mesh);
        let mut sizes = vec![([4.0, 4.5], 4.5), ([5.5, 9.5], 7.0), ([5.5, 9.5], 18.0)];
        if design == Some(&Design::SlabFlats) {
            sizes = vec![([9.0, 24.0], 37.2), ([39.0, 10.0], 62.0)];
        }
        for (half, height_m) in sizes {
            for seed in 0..3 {
                let b = PlacedBuilding {
                    building: Outline {
                        footprint: OrientedRect {
                            centre: [7.0, 9.0],
                            half,
                            yaw: 0.77,
                        },
                        height_m,
                        form: design
                            .map_or(timefly_core::settlement::layout::FORM_HOUSE, |d| d.form()),
                        material: MaterialId(0),
                    },
                    ground_m: 40.0,
                    seed: pcg(seed),
                    kit: KitId(0),
                    mesh: mesh as u16,
                    platform_base_m: None,
                    platform: Default::default(),
                    temperate: true,
                    band: Band::Any,
                    block_offset: [0.0; 3],
                    chimney: None,
                };
                let with_balconies = balconies::variant(b.mesh, &b.building, false);
                let form = with_balconies.map_or(&forms[mesh], |k| &flats[k]);
                let order = Order {
                    building: Building::Built(b, form.clone()),
                    part: WorldPart::NorthernEurope,
                    lat_lon: [48.9, 2.4],
                    year: YearCe(1776.0),
                    grid: Arc::clone(&grid),
                    settings: LodSettings::region(),
                    neighbours: Vec::new(),
                    stalls: Vec::new(),
                    shops: Vec::new(),
                    hour: Hour {
                        night: 0.0,
                        gain: 1.0,
                    },
                };
                let Some(made) = order.make() else { continue };
                kinds.insert(*name);
                balconied += usize::from(with_balconies.is_some());
                let own: Vec<Obstacle> = b.obstacles().collect();
                let inside = &made.inside;
                let boxes = solid::outer(&made.stand, &own, inside);
                for w in &inside.ways {
                    let into = |k: u8| made.stand.region(w.middle(0.7 - 0.1 * f32::from(k)));
                    let held = (0..12).find(|k| boxes.iter().any(|o| o.holds(into(*k), 0.1)));
                    if let Some(k) = held {
                        stopped.push(format!("{name} {height_m} m: {:?} at {k}", w.side));
                    }
                }
            }
        }
    }
    println!("{} kinds, {balconied} with balconies", kinds.len());
    assert!(stopped.is_empty(), "{} {stopped:#?}", stopped.len());
}

#[test]
fn oversized_or_tall_built_buildings_are_not_opened_and_hidden_ones_shut() {
    use timefly_core::settlement::{
        Building as Outline, KitId, MaterialId, OrientedRect, layout::FORM_HOUSE,
    };
    let make_b = |half: [f64; 2], height_m: f32, seed: u32| PlacedBuilding {
        building: Outline {
            footprint: OrientedRect {
                centre: [0.0, 0.0],
                half,
                yaw: 0.0,
            },
            height_m,
            form: FORM_HOUSE,
            material: MaterialId(0),
        },
        ground_m: 40.0,
        seed,
        kit: KitId(0),
        mesh: 0,
        platform_base_m: None,
        platform: Default::default(),
        temperate: true,
        band: Band::Any,
        block_offset: [0.0; 3],
        chimney: None,
    };
    let qualifying_seed = (0u32..1000)
        .find(|&s| pcg(s ^ 0x51a7_33c5).is_multiple_of(ONE_IN))
        .expect("a seed passing ONE_IN");
    assert!(airs(&make_b([10.0, 10.0], 12.0, qualifying_seed)));
    assert!(
        !airs(&make_b([20.0, 15.0], 12.0, qualifying_seed)),
        "1200 m² > 900 m² cap"
    );
    assert!(
        !airs(&make_b([10.0, 10.0], 45.0, qualifying_seed)),
        "45 m > 40 m cap"
    );

    let mut app = town(DVec3::new(0.0, 48.0, 0.0));
    let open = |w: &World| w.resource::<Homes>().open.len();
    assert!(run_until(&mut app, |w| open(w) >= 1), "no home opened");
    let key = *app.world().resource::<Homes>().open.keys().next().unwrap();
    let entity = drawn_as(app.world().resource::<SettlementTiles>(), key).expect("drawn entity");
    app.world_mut()
        .entity_mut(entity)
        .insert(Visibility::Hidden);
    app.update();
    app.update();
    assert!(
        !app.world().resource::<Homes>().open.contains_key(&key),
        "hiding a built exterior must shut its home"
    );
}
