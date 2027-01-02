//! New York's subway: the entrances on its sidewalks and the stations under them. The table and
//! the rules are [`timefly_core::transport::subway`]'s, the plans and models
//! [`timefly_railways::subway`]'s. This module lays out the stations near the fly on the region's
//! ground, draws them, runs their trains ([`trains`]), and publishes their rooms ([`Underground::stations`]) and what the fly
//! meets there ([`SubwayObstacles`]), and the signs that show it the ways in ([`beckons`]).
//!
//! The street itself is opened over the stairs where it is drawn: the ground by
//! [`crate::railways`], which owns the terrain's cuts, and the roads and sidewalks by the
//! settlements' meshes.
//!
//! An entrance is drawn from [`STREET_M`]. What is under it is only drawn from [`INSIDE_M`]:
//! nothing of it can be seen from farther off, and the ground is whole there.
//!
//! The stations of the elevated lines are [`raised`]'s, and the fly's rides on the trains
//! [`ride`]'s.

mod beckons;
mod boarding;
mod clocks;
mod gates;
mod raised;
mod ride;
mod trains;

use std::collections::BTreeMap;
use std::sync::{Arc, Weak};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::flight::underground::Room;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::drawn_ground_m;
use timefly_core::transport::subway::{self as stations, Station};
use timefly_railways::subway::{
    Era, Interior, Plan, Street, floor_texture, herringbone_texture, interior, street, tile_texture,
};
use timefly_wording::ads::City;

use self::boarding::{BoardedRider, CommuterPart, StationCommuters};
use self::raised::Elevated;
use self::ride::{Lines, Ride};
use self::trains::{CarPaints, Frame, Trains, Yard};
use crate::application::flight::{Carry, FlyCarry, FlyEye};
use crate::application::schedule::CarrySystems;
use crate::application::view::Underground;
use crate::landmarks::eyes::SubwayBeckons;
use crate::people::{head_on, lamplit};
use crate::railways::ElevatedLines;
use crate::scatter::ScatterAnchor;
use crate::scene::obstacles::SubwayObstacles;
use crate::scene::{AdSheet, PrintedPage, REGION_SUN_DIRECTION, TERRAIN_LAYER, TUNNEL_LAYER};
use crate::terrain::{TerrainScene, TerrainSceneSystems};

/// How far (m) from the fly the entrances on the street are drawn.
const STREET_M: f64 = 700.0;
/// How far (m) from the nearest of its entrances a station's inside is drawn: a little past
/// where the ground opens over a stair (`STAIR_RANGE_M` in `ground.wesl`).
const INSIDE_M: f64 = 330.0;
/// Past those, what is drawn stays this much longer (m), so that a fly on the line does not have
/// it come and go.
const KEEP_M: f64 = 60.0;
/// The stations near the fly are looked up again once it has moved this far (m).
const LOOK_AGAIN_M: f64 = 25.0;

pub struct SubwayPlugin;

impl Plugin for SubwayPlugin {
    #[tracing::instrument(name = "SubwayPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<Underground>()
            .init_resource::<SubwayObstacles>()
            .init_resource::<FlyCarry>()
            .init_resource::<AdSheet>()
            .init_resource::<SubwayBeckons>()
            .add_systems(Update, sync.in_set(CarrySystems).after(TerrainSceneSystems));
    }
}

/// A station laid out on the region's ground, with its street models.
struct Laid {
    plan: Plan,
    rooms: Vec<Room>,
    obstacles: Vec<Obstacle>,
    street: Option<Street>,
}

/// A station near the fly.
struct Near {
    station: &'static Station,
    laying: Option<Task<Laid>>,
    laid: Option<Arc<Laid>>,
    root: Option<Entity>,
    /// Its inside on its way, and drawn.
    building: Option<Task<Interior>>,
    inside: Option<Entity>,
    /// The fly's train goes by it unseen.
    passed: bool,
    /// What shuts its tunnels off, and whether that is hidden.
    ends: Option<(Entity, bool)>,
    /// Its trains, which run while its inside is drawn.
    trains: Option<Trains>,
    /// Articulated commuters waiting on benches and boarding/alighting open trains.
    commuters: Option<StationCommuters>,
}

/// What the stations are drawn in.
struct Paints {
    iron: Handle<StandardMaterial>,
    globes: Handle<StandardMaterial>,
    tiled: Handle<StandardMaterial>,
    floor: Handle<StandardMaterial>,
    woven: Handle<StandardMaterial>,
    plain: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    ads: Handle<StandardMaterial>,
    /// The words of the newspapers that are read on the trains, and the covers of the books.
    news: Handle<StandardMaterial>,
    covers: Handle<StandardMaterial>,
    /// Lit variants for printed newspapers and book covers on open elevated platforms.
    open_news: Handle<StandardMaterial>,
    open_covers: Handle<StandardMaterial>,
    cars: CarPaints,
}

#[derive(Default)]
struct Network {
    grid: Weak<RegionGrid>,
    looked_from: Option<DVec2>,
    near: BTreeMap<&'static str, Near>,
    /// The stations over the streets, with their lines' trains.
    elevated: Elevated,
    paints: Option<Paints>,
    yard: Yard,
    ride: Ride,
    /// The station that is laid out for the fly's train.
    wanted: Option<usize>,
    /// How far the fly has come up from under the street, from 0 to 1.
    outside: f32,
}

impl Network {
    /// Takes down every station; whether there were any.
    fn clear(&mut self, commands: &mut Commands) -> bool {
        let any = self.elevated.clear(commands) || !self.near.is_empty();
        for (_, near) in std::mem::take(&mut self.near) {
            near.take_down(commands);
        }
        self.ride.clear(commands);
        self.wanted = None;
        self.grid = Weak::new();
        self.looked_from = None;
        any
    }
}

impl Near {
    fn take_down(self, commands: &mut Commands) {
        if let Some(root) = self.root {
            commands.entity(root).despawn();
        }
    }
}

/// What the stations are drawn with.
#[derive(SystemParam)]
struct Drawing<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    ads: ResMut<'w, AdSheet>,
}

/// Articulated commuter entities updated each frame alongside the stations.
#[derive(SystemParam)]
struct CommuterQueries<'w, 's> {
    boarded: Query<'w, 's, (Entity, &'static mut BoardedRider)>,
    places: Query<'w, 's, &'static mut Transform, With<CommuterPart>>,
}

#[expect(clippy::too_many_arguments, reason = "Bevy system parameters")]
fn sync(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    mut assets: Drawing,
    (time, lines): (Option<Res<Time>>, Query<&ElevatedLines>),
    (mut underground, mut obstacles, mut carry, signs): (
        ResMut<Underground>,
        ResMut<SubwayObstacles>,
        ResMut<FlyCarry>,
        Option<ResMut<SubwayBeckons>>,
    ),
    mut commuters: CommuterQueries,
    mut network: Local<Network>,
) {
    let net = &mut *network;
    let current = scene.as_deref().zip(fly.spot());
    let same = current
        .as_ref()
        .is_some_and(|(s, _)| net.grid.ptr_eq(&Arc::downgrade(&s.grid)));
    let mut changed = !same && net.clear(&mut commands);
    if !same && assets.ads.wanted().is_some() {
        assets.ads.put_away();
    }
    let mut cars = (Vec::new(), Vec::new(), false);
    let at = current.as_ref().map(|(_, fly)| fly.pos_m);
    let passed_s = time.as_ref().map_or(0.0, |t| t.delta_secs());
    if let Some((scene, fly)) = current {
        net.grid = Arc::downgrade(&scene.grid);
        let eye = fly.pos_m.xz();
        let wanted = net.ride.wanted();
        if std::mem::replace(&mut net.wanted, wanted) != wanted {
            net.looked_from = None;
        }
        if net
            .looked_from
            .is_none_or(|p| p.distance(eye) > LOOK_AGAIN_M)
        {
            net.looked_from = Some(eye);
            changed |= look_round(net, &mut commands, scene, eye);
        }
        let era = Era {
            year: scene.grid.spec.snapshot.year(),
        };
        changed |= build(net, &mut commands, &mut assets, era, eye);
        if assets.ads.wanted().is_none() && (!net.near.is_empty() || net.elevated.any()) {
            let near = City::near(&scene.grid.spec.frame().basis());
            let city = near.unwrap_or(City::NewYork);
            assets.ads.ask(era.year, city);
        }
        // Where the tracks are being laid again, both are there for a moment.
        net.elevated.follow(&mut commands, lines.iter().last());
        let paints = net.paints.get_or_insert_with(|| Paints::new(&mut assets));
        let meshes = &mut *assets.meshes;
        changed |= net
            .elevated
            .build(&mut commands, meshes, paints, scene, eye);
        if let Some(time) = time {
            let clock_s = time.elapsed_secs_f64();
            carry.0 = run_trains(net, &mut commands, &mut assets, era, clock_s, fly.pos_m);
            let lines = Lines {
                near: &mut net.near,
                elevated: &mut net.elevated,
            };
            let fly_car = net.ride.fly_car(&lines);
            let at = carry.0.map_or(fly.pos_m, |c| c.pos_m);
            cars = (
                net.ride.room(&lines).into_iter().collect(),
                net.ride.walls(&lines, at),
                net.ride.is_shut_in(&lines),
            );
            // Aboard a train on its way there is only the train.
            if !cars.2 {
                let trains = lines.near.values().filter_map(|n| n.trains.as_ref());
                cars.1.extend(trains.flat_map(|t| t.platform_doors(at)));
            }
            step_commuters(
                net,
                &mut commands,
                &mut assets.meshes,
                &mut commuters,
                clock_s,
                fly_car,
                passed_s,
            );
        }
    }
    if changed {
        publish(net, &mut underground, &mut obstacles);
    }
    let dark = net.ride.is_dark();
    if underground.dark != dark {
        underground.dark = dark;
    }
    if underground.car.0 != cars.0 {
        underground.car.0 = cars.0;
    }
    if obstacles.cars != cars.1 || obstacles.shut_in != cars.2 {
        // They are read every frame, unlike the rest.
        let obstacles = obstacles.bypass_change_detection();
        (obstacles.cars, obstacles.shut_in) = (cars.1, cars.2);
    }
    if let Some(mut signs) = signs {
        signs.0 = beckons::around(net, &underground, at, passed_s);
    }
}

fn step_commuters(
    net: &mut Network,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    queries: &mut CommuterQueries,
    clock_s: f64,
    fly_car: Option<Entity>,
    passed_s: f32,
) {
    let boarded = &mut queries.boarded;
    let places = &mut queries.places;
    boarding::step_boarded(commands, passed_s, boarded, places);
    for near in net.near.values_mut() {
        if let (Some(commuters), Some(trains), Some(laid), Some(inside)) =
            (&mut near.commuters, &near.trains, &near.laid, near.inside)
        {
            let open = trains.open_trains(clock_s);
            commuters.step(
                commands,
                meshes,
                places,
                inside,
                laid.plan.origin,
                &open,
                fly_car,
                passed_s,
                |a, b, y, posts| laid.plan.clear_walk(a, b, y, posts),
            );
        }
    }
    net.elevated
        .step_commuters(commands, meshes, places, clock_s, fly_car, passed_s);
}

/// Starts laying out the stations the fly has come near and takes down those it has left. Whether
/// it took any down.
fn look_round(
    net: &mut Network,
    commands: &mut Commands,
    scene: &TerrainScene,
    eye: DVec2,
) -> bool {
    let spec = &scene.grid.spec;
    let year = spec.snapshot.year();
    let basis = spec.frame().basis();
    let reach = |station: &Station, site: &stations::Site| {
        let stairs = station.stairs.iter().map(|s| site.at(s.at).distance(eye));
        stairs.fold(f64::INFINITY, f64::min)
    };
    let mut old = std::mem::take(&mut net.near);
    // The next station of the fly's train may be far off.
    let wanted = net.wanted.map(|i| &stations::stations()[i]);
    let is_wanted = |station: &Station| wanted.is_some_and(|w| w.stop == station.stop);
    let next = wanted.and_then(|s| Some((s, s.site(&basis)?)));
    let round = stations::near_by(&basis, year, eye, STREET_M + KEEP_M);
    let round = round.into_iter().filter(|(s, _)| !is_wanted(s));
    for (station, site) in round.chain(next) {
        let away = if is_wanted(station) {
            0.0
        } else {
            reach(station, &site)
        };
        if let Some(near) = old.remove(station.stop.as_str()) {
            if away < STREET_M + KEEP_M {
                net.near.insert(&station.stop, near);
            } else {
                old.insert(&station.stop, near);
            }
        } else if away < STREET_M {
            let (grid, settings) = (Arc::clone(&scene.grid), scene.settings);
            let laying = AsyncComputeTaskPool::get().spawn(async move {
                let ground = |p: DVec2| f64::from(drawn_ground_m(&grid, &settings, p.x, p.y, 0));
                let era = Era { year };
                let plan = Plan::new(station, &site, era, ground);
                Laid {
                    rooms: plan.rooms(),
                    obstacles: plan.obstacles(),
                    street: Some(street(&plan, station, era, REGION_SUN_DIRECTION)),
                    plan,
                }
            });
            net.near.insert(
                &station.stop,
                Near {
                    station,
                    laying: Some(laying),
                    laid: None,
                    root: None,
                    building: None,
                    inside: None,
                    passed: false,
                    ends: None,
                    trains: None,
                    commuters: None,
                },
            );
        }
    }
    let left = !old.is_empty();
    for (_, near) in old {
        near.take_down(commands);
    }
    left
}

/// Draws what has been built since the last frame, and starts or takes down the insides as the
/// fly comes and goes. Whether another station has been laid out.
fn build(
    net: &mut Network,
    commands: &mut Commands,
    assets: &mut Drawing,
    era: Era,
    eye: DVec2,
) -> bool {
    let mut more = false;
    let wanted = net.wanted.map(|i| stations::stations()[i].stop.as_str());
    for near in net.near.values_mut() {
        let paints = net.paints.get_or_insert_with(|| Paints::new(assets));
        let meshes = &mut *assets.meshes;
        if let Some(mut laid) = finished(&mut near.laying) {
            let street = laid.street.take().expect("a station's street, drawn once");
            near.root = Some(spawn_street(commands, meshes, paints, &laid.plan, street));
            near.laid = Some(Arc::new(laid));
            more = true;
        }
        let (Some(laid), Some(root)) = (&near.laid, near.root) else {
            continue;
        };
        let away = if wanted == Some(near.station.stop.as_str()) {
            0.0
        } else {
            laid.plan.distance_to_street_m(eye)
        };
        if away > INSIDE_M + KEEP_M {
            near.building = None;
            if let Some(inside) = near.inside.take() {
                commands.entity(inside).despawn();
                near.ends = None;
                near.passed = false;
                near.trains = None;
                near.commuters = None;
            }
        } else if away < INSIDE_M && near.inside.is_none() && near.building.is_none() {
            let (laid, station) = (Arc::clone(laid), near.station);
            let task = async move { interior(&laid.plan, station, era) };
            near.building = Some(AsyncComputeTaskPool::get().spawn(task));
        }
        if let Some(built) = finished(&mut near.building) {
            let (inside, ends, commuters) = spawn_inside(commands, meshes, paints, root, built);
            near.inside = Some(inside);
            near.ends = Some((ends, false));
            near.trains = Some(Trains::new(near.station, &laid.plan, era));
            near.commuters = commuters;
        }
    }
    more
}

/// Moves the trains of every station whose inside is drawn, and the one the fly is on: how that
/// has moved the fly.
fn run_trains(
    net: &mut Network,
    commands: &mut Commands,
    assets: &mut Drawing,
    era: Era,
    clock_s: f64,
    eye: DVec3,
) -> Option<Carry> {
    let paints = net.paints.as_ref()?;
    let mut frame = Frame {
        commands,
        meshes: &mut assets.meshes,
        cars: &paints.cars,
        plain: &paints.plain,
        glass: &paints.glass,
        ads: &paints.ads,
        news: &paints.news,
        covers: &paints.covers,
        yard: &mut net.yard,
        era,
        clock_s,
        eye,
    };
    let mut lines = Lines {
        near: &mut net.near,
        elevated: &mut net.elevated,
    };
    net.ride.hand_on(&mut frame, &mut lines);
    for near in lines.near.values_mut() {
        if let (Some(trains), Some(laid), Some(inside)) =
            (&mut near.trains, &near.laid, near.inside)
        {
            trains.run(&mut frame, &laid.plan, inside);
        }
    }
    lines.elevated.run_trains(&mut frame, net.ride.line_train());
    net.ride.draw(&mut frame, &lines);
    let carry = net.ride.follow(&frame, &lines);
    for (stop, near) in lines.near.iter_mut() {
        let through = net.ride.goes_through(stop);
        if let Some((ends, hidden)) = &mut near.ends
            && std::mem::replace(hidden, through) != through
        {
            frame.commands.entity(*ends).insert(seen(!through));
        }
        let passed = net.ride.passes(stop);
        if let Some(inside) = near.inside
            && std::mem::replace(&mut near.passed, passed) != passed
        {
            frame.commands.entity(inside).insert(seen(!passed));
        }
    }
    carry
}

fn seen(yes: bool) -> Visibility {
    if yes {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// The task's result once it has one; the task is then gone.
fn finished<T>(task: &mut Option<Task<T>>) -> Option<T> {
    let done = block_on(poll_once(task.as_mut()?))?;
    *task = None;
    Some(done)
}

/// A mesh of a station, in the metres of its parent.
fn part(mesh: Handle<Mesh>, material: &Handle<StandardMaterial>) -> impl Bundle {
    (
        Mesh3d(mesh),
        MeshMaterial3d(material.clone()),
        RenderLayers::layer(TERRAIN_LAYER),
    )
}

/// A part of what is drawn in the dark between stations too.
fn tunnel_part(mesh: Handle<Mesh>, material: &Handle<StandardMaterial>) -> impl Bundle {
    (
        Mesh3d(mesh),
        MeshMaterial3d(material.clone()),
        RenderLayers::from_layers(&[TERRAIN_LAYER, TUNNEL_LAYER]),
    )
}

fn spawn_street(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    paints: &Paints,
    plan: &Plan,
    street: Street,
) -> Entity {
    commands
        .spawn((
            ScatterAnchor {
                local_m: plan.origin,
            },
            part(meshes.add(street.iron), &paints.iron),
        ))
        .with_child((
            part(meshes.add(street.globes), &paints.globes),
            NotShadowCaster,
        ))
        .id()
}

fn spawn_inside(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    paints: &Paints,
    root: Entity,
    built: Interior,
) -> (Entity, Entity, Option<StationCommuters>) {
    let inside = commands
        .spawn((
            part(meshes.add(built.tiled), &paints.tiled),
            NotShadowCaster,
            ChildOf(root),
        ))
        .with_child((
            part(meshes.add(built.floor), &paints.floor),
            NotShadowCaster,
        ))
        .with_child((
            part(meshes.add(built.plain), &paints.plain),
            NotShadowCaster,
        ))
        .with_child((
            part(meshes.add(built.glow), &paints.globes),
            NotShadowCaster,
        ))
        .with_child((part(meshes.add(built.ads), &paints.ads), NotShadowCaster))
        .id();
    let ends = commands
        .spawn((
            part(meshes.add(built.ends), &paints.plain),
            NotShadowCaster,
            Visibility::Inherited,
            ChildOf(inside),
        ))
        .id();
    if let Some(woven) = built.woven {
        commands.spawn((
            part(meshes.add(woven), &paints.woven),
            NotShadowCaster,
            ChildOf(inside),
        ));
    }
    let commuters = built.people.map(|mut people| {
        let commuters = StationCommuters::spawn(commands, meshes, inside, &mut people, false, 0.0);
        let look = (
            lamplit(),
            RenderLayers::layer(TERRAIN_LAYER),
            NotShadowCaster,
        );
        if people.bodies.count_vertices() > 0 || !people.heads.is_empty() {
            let bodies = commands
                .spawn((
                    Mesh3d(meshes.add(people.bodies)),
                    look.clone(),
                    Transform::default(),
                    Visibility::Inherited,
                    ChildOf(inside),
                ))
                .id();
            for head in people.heads {
                commands.spawn((head_on(bodies, head), look.clone()));
            }
        }
        if let Some((print, mesh)) = people.news {
            commands.spawn((
                part(meshes.add(mesh), &paints.news),
                PrintedPage(print),
                NotShadowCaster,
                ChildOf(inside),
            ));
        }
        if let Some((print, mesh)) = people.covers {
            commands.spawn((
                part(meshes.add(mesh), &paints.covers),
                PrintedPage(print),
                NotShadowCaster,
                ChildOf(inside),
            ));
        }
        commuters
    });
    (inside, ends, commuters)
}

/// Puts the laid stations' rooms and obstacles where the flight reads them.
fn publish(net: &Network, underground: &mut Underground, obstacles: &mut SubwayObstacles) {
    let laid = || net.near.values().filter_map(|n| n.laid.as_deref());
    underground.stations.0 = laid().flat_map(|l| l.rooms.iter().cloned()).collect();
    obstacles.street = laid()
        .flat_map(|l| l.plan.over_street(&l.obstacles).copied())
        .chain(net.elevated.solid())
        .collect();
    obstacles.inside = laid().flat_map(|l| l.obstacles.iter().copied()).collect();
}

impl Paints {
    fn new(assets: &mut Drawing) -> Self {
        let (materials, images) = (&mut *assets.materials, &mut *assets.images);
        // Under the street there is no sun: the colours are as bright as the lamps leave them.
        let unlit = StandardMaterial {
            unlit: true,
            ..default()
        };
        let open_print = StandardMaterial {
            perceptual_roughness: 0.7,
            reflectance: 0.1,
            emissive: LinearRgba::rgb(0.05, 0.05, 0.048),
            ..default()
        };
        Self {
            iron: materials.add(StandardMaterial {
                perceptual_roughness: 0.55,
                reflectance: 0.3,
                ..default()
            }),
            globes: materials.add(unlit.clone()),
            tiled: materials.add(StandardMaterial {
                base_color_texture: Some(images.add(tiles(tile_texture()))),
                ..unlit.clone()
            }),
            floor: materials.add(StandardMaterial {
                base_color_texture: Some(images.add(tiles(floor_texture()))),
                ..unlit.clone()
            }),
            woven: materials.add(StandardMaterial {
                base_color_texture: Some(images.add(tiles(herringbone_texture()))),
                ..unlit.clone()
            }),
            glass: materials.add(StandardMaterial {
                base_color: Color::WHITE.with_alpha(0.16),
                alpha_mode: AlphaMode::Blend,
                ..unlit.clone()
            }),
            news: materials.add(unlit.clone()),
            covers: materials.add(unlit.clone()),
            open_news: materials.add(open_print.clone()),
            open_covers: materials.add(open_print),
            plain: materials.add(unlit),
            ads: assets.ads.material(materials),
            cars: CarPaints::new(materials),
        }
    }
}

/// The texture of a wall's or a vault's tiles: its side, its sizes and their texels.
fn tiles((side, levels, data): (u32, u32, Vec<u8>)) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fly_camera::FlyState;
    use crate::landmarks::eyes::Beckon;
    use crate::terrain::testkit::{region, scene_app};
    use timefly_landmarks::beckon::Sign;

    fn run_until(app: &mut App, done: impl Fn(&World) -> bool) -> bool {
        (0..600).any(|_| {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(5));
            done(app.world())
        })
    }

    #[test]
    fn a_station_opens_by_the_fly_and_goes_with_its_region() {
        // Over Canal Street, whose stations opened from 1904 to 1932.
        let grid = region(40.7188, -74.0005, 1950, |_, _| 5.);
        let mut app = scene_app(&grid);
        app.init_resource::<Underground>()
            .init_resource::<SubwayObstacles>()
            .init_resource::<FlyCarry>()
            .init_resource::<AdSheet>()
            .init_resource::<FlyState>()
            .add_systems(Update, sync);
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(0., 60., 0.);
        let rooms = |w: &World| w.resource::<Underground>().stations.0.len();
        assert!(run_until(&mut app, |w| rooms(w) > 50), "the rooms");
        let met = app.world().resource::<SubwayObstacles>();
        assert!(!met.street.is_empty() && met.street.len() < met.inside.len() / 4);
        // The street is dropped with the ground, and the inside hangs below it.
        let mut drawn = app.world_mut().query_filtered::<(), With<Mesh3d>>();
        let count =
            |app: &mut App, q: &mut QueryState<(), With<Mesh3d>>| q.iter(app.world()).count();
        assert!(count(&mut app, &mut drawn) >= 5);
        let mut faces = app
            .world_mut()
            .query_filtered::<(), With<crate::people::Face>>();
        let waiters = (0..600).any(|_| {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(5));
            faces.iter(app.world()).next().is_some()
        });
        assert!(waiters, "expected platform waiters");

        // Far from every station nothing is left.
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(30_000., 60., 30_000.);
        assert!(run_until(&mut app, |w| rooms(w) == 0), "the fly left");
        assert!(app.world().resource::<SubwayObstacles>().inside.is_empty());
        assert_eq!(
            faces.iter(app.world()).count(),
            0,
            "expected waiters despawned"
        );

        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(0., 60., 0.);
        assert!(run_until(&mut app, |w| rooms(w) > 50), "and came back");
        app.world_mut()
            .remove_resource::<crate::region::ActiveRegion>();
        assert!(run_until(&mut app, |w| rooms(w) == 0), "the region is gone");
    }

    #[test]
    fn trains_come_and_go_while_the_fly_is_near() {
        use crate::audio::SoundTake;
        use crate::scene::obstacles::mobile::Body;
        // Over Canal Street's platforms.
        let grid = region(40.7188, -74.0005, 1950, |_, _| 5.);
        let mut app = scene_app(&grid);
        app.init_resource::<Underground>()
            .init_resource::<SubwayObstacles>()
            .init_resource::<FlyCarry>()
            .init_resource::<AdSheet>()
            .init_resource::<FlyState>()
            .insert_resource(Time::<()>::default())
            .add_systems(Update, sync);
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(0., 7., 0.);
        let mut cars = app.world_mut().query::<(&Body, &Transform, &Visibility)>();
        let mut takes = app.world_mut().query::<&SoundTake>();
        let mut step = |app: &mut App, by: f32| {
            let by = std::time::Duration::from_secs_f32(by);
            app.world_mut().resource_mut::<Time>().advance_by(by);
            app.update();
            let at: Vec<_> = cars.iter(app.world()).map(|(_, t, _)| *t).collect();
            (at, takes.iter(app.world()).count())
        };
        let come = (0..2_000).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(5));
            step(&mut app, 0.05).0.len() > 5
        });
        assert!(come, "no train came");
        // Some move, and each train is heard.
        let (before, _) = step(&mut app, 0.05);
        let (after, heard) = step(&mut app, 0.05);
        assert!(heard > 0 && heard <= after.len() / 3);
        assert_ne!(before, after);

        // From high over the street there is nothing to see of them.
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(0., 200., 0.);
        assert_eq!(step(&mut app, 0.05), (Vec::new(), 0));
    }

    /// The signs over the stairs, and the arrows in the trains' doors.
    fn signs(app: &App) -> [Vec<Beckon>; 2] {
        let all = &app.world().resource::<SubwayBeckons>().0;
        [Sign::Train, Sign::Door].map(|sign| {
            let of = all.iter().filter(|(_, b)| b.sign == sign);
            of.map(|(_, b)| *b).collect()
        })
    }

    #[test]
    fn a_train_and_an_arrow_show_the_stairs_by_the_fly_until_it_is_down_one() {
        let grid = region(40.7188, -74.0005, 1950, |_, _| 5.);
        let mut app = scene_app(&grid);
        app.init_resource::<Underground>()
            .init_resource::<SubwayObstacles>()
            .init_resource::<FlyCarry>()
            .init_resource::<AdSheet>()
            .init_resource::<SubwayBeckons>()
            .init_resource::<FlyState>()
            .insert_resource(Time::<()>::default())
            .add_systems(Update, sync);
        // The signs once `done` holds of them, the fly at `pos_m`: they fade in and out.
        let wait = |app: &mut App, pos_m: DVec3, done: fn(usize) -> bool| {
            app.world_mut().resource_mut::<FlyState>().pos_m = pos_m;
            (0..600).any(|_| {
                std::thread::sleep(std::time::Duration::from_millis(5));
                app.update();
                done(signs(app)[0].len())
            })
        };
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(0., 60., 0.);
        let rooms = |w: &World| w.resource::<Underground>().stations.0.len();
        assert!(run_until(&mut app, |w| rooms(w) > 50), "the rooms");
        let street = DVec3::new(0., 60., 0.);
        assert!(wait(&mut app, street, |n| n > 3), "by the stairs");
        let shown = signs(&app)[0].clone();
        assert!(shown.iter().all(|b| b.arrow == 1.0));
        assert!(shown.iter().all(|b| b.at.y > 7.0), "over the street");

        // High up none is near; down among the rooms none is seen.
        let high = DVec3::new(0., 600., 0.);
        assert!(wait(&mut app, high, |n| n == 0), "high up");
        assert!(wait(&mut app, street, |n| n > 3), "down again");
        let deep = app.world().resource::<Underground>().stations.0.clone();
        let low = deep.iter().map(|r| r.ends[0]).find(|p| p.y < -2.0);
        let low = low.expect("a platform") + DVec3::Y;
        assert!(wait(&mut app, low, |n| n == 0), "among the rooms");
        assert!(wait(&mut app, street, |n| n > 3), "back up");
    }

    #[test]
    fn an_arrow_stands_in_each_open_door_by_the_fly() {
        let grid = region(40.7188, -74.0005, 1950, |_, _| 5.);
        let mut app = scene_app(&grid);
        app.init_resource::<Underground>()
            .init_resource::<SubwayObstacles>()
            .init_resource::<FlyCarry>()
            .init_resource::<AdSheet>()
            .init_resource::<SubwayBeckons>()
            .init_resource::<FlyState>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(200),
            ))
            .add_systems(Update, sync);
        // Near enough to every track by the stairs for the doors to be told apart.
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(0., 7., 0.);
        let mut most = 0;
        let mut gone = false;
        for _ in 0..6_000 {
            std::thread::sleep(std::time::Duration::from_millis(1));
            app.update();
            let doors = signs(&app)[1].len();
            most = most.max(doors);
            gone = most > 0 && doors == 0;
            if gone {
                break;
            }
        }
        assert!(most > 1, "{most} doors");
        assert!(gone, "they went as the doors shut");
    }

    #[test]
    fn there_is_no_subway_before_1904() {
        let grid = region(40.7188, -74.0005, 1900, |_, _| 5.);
        let mut app = scene_app(&grid);
        app.init_resource::<Underground>()
            .init_resource::<SubwayObstacles>()
            .init_resource::<FlyCarry>()
            .init_resource::<AdSheet>()
            .init_resource::<FlyState>()
            .add_systems(Update, sync);
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(0., 60., 0.);
        for _ in 0..20 {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(
            *app.world().resource::<Underground>(),
            Underground::default()
        );
    }

    #[test]
    fn the_ground_opens_only_where_the_stairs_are_drawn() {
        let shader = include_str!("../../timefly/assets/shaders/ground.wesl");
        let line = shader
            .lines()
            .find_map(|l| l.strip_prefix("const STAIR_RANGE_M: f32 = "))
            .expect("the shader's range");
        let range: f64 = line.trim_end_matches(';').parse().expect("a number");
        assert!(range < INSIDE_M, "{range} m");
    }

    #[test]
    fn the_tiles_have_every_mip_level() {
        for picture in [tile_texture(), floor_texture(), herringbone_texture()] {
            let image = tiles(picture);
            let levels = image.texture_descriptor.mip_level_count;
            let texels: u32 = (0..levels).map(|l| (image.width() >> l).pow(2)).sum();
            assert_eq!(image.width() >> (levels - 1), 1);
            assert_eq!(image.data.map(|d| d.len()), Some(texels as usize * 4));
        }
    }
}
