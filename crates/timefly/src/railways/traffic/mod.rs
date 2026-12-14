//! Dispatch one nearby service per network, with each vehicle following its own
//! distance along the drawn track. Nothing is simulated on distant tiles.
mod models;
mod route;

use super::{FlyState, HEADER, RegionGrid, ScatterAnchor, TERRAIN_LAYER, TerrainScene};
use crate::plants::obstacles::mobile::TrackOrigin;
use bevy::{camera::visibility::RenderLayers, math::DVec3, prelude::*};
use models::Car::{self, *};
#[cfg(test)]
pub(super) use route::Graph;
use route::Route;
use std::{
    collections::{BTreeMap, HashMap},
    io::Read,
    sync::{Arc, LazyLock, Weak},
};

// The bake keys each frame by the raw tile digest. Never apply service
// classifications to a different revision of the track geometry.
pub(super) fn classes(raw: &[u8]) -> Vec<u8> {
    let hash = timefly_core::sha256::sha256(raw);
    let mut data = include_bytes!("../../../../../data/railways/traffic.bin").as_slice();
    while let Some((header, rest)) = data.split_at_checked(36) {
        let n = u32::from_le_bytes(header[32..].try_into().unwrap()) as usize;
        let Some((frame, tail)) = rest.split_at_checked(n) else {
            break;
        };
        data = tail;
        if header[..32] != hash {
            continue;
        }
        let count = (raw.len() - HEADER) / 12;
        let mut classes = Vec::with_capacity(count);
        if let Ok(reader) = ruzstd::decoding::StreamingDecoder::new_with_max_window_size(
            frame,
            super::MAX_TILE_BYTES,
        ) && reader.take(count as u64 + 1).read_to_end(&mut classes).ok() == Some(count)
        {
            return classes;
        }
        break;
    }
    Vec::new()
}

// Modern urban service bytes from bake_urban_rail.py.
pub(super) const SUBWAY: u8 = 6;
pub(super) const LIGHT_RAIL: u8 = 7;
pub(super) const STRADDLE: u8 = 8;
pub(super) const SUSPENDED: u8 = 9;

// Use the same city boundaries as the survey bake, evaluated on the track.
fn metro((lat, lon): (f64, f64)) -> &'static [Car] {
    static BOXES: LazyLock<BTreeMap<String, [f64; 4]>> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../../../data/railways/boxes.json")).unwrap()
    });
    let inside = |city: &str| {
        let [west, south, east, north] = BOXES[city];
        (west..=east).contains(&lon) && (south..=north).contains(&lat)
    };
    if inside("Chicago") {
        &[ChicagoCab, Chicago, Chicago, ChicagoCab]
    } else if inside("NewYork") {
        &[NewYorkCab, NewYork, NewYork, NewYorkCab]
    } else if inside("Vancouver") {
        &[SkyTrainCab, SkyTrain, SkyTrain, SkyTrainCab]
    } else {
        &[MetroCab, Metro, Metro, MetroCab]
    }
}

// Representative services, not a timetable.
fn service<const TRAM: bool>(
    year: i32,
    class: u8,
    freight: bool,
    location: (f64, f64),
) -> (Car, f32, &'static [Car]) {
    if TRAM {
        return match (year, class) {
            (_, 8) => (Lisbon, 5., &[Lisbon]),
            (_, 10) => (StCharles, 6., &[StCharles]),
            (_, 11) => (Canal, 6., &[Canal]),
            (..=1939, _) => (Trolley, 5., &[Trolley]),
            (_, 9) | (1940..=1989, _) | (..=2013, 7) => (Pcc, 7., &[Pcc]),
            (_, 7) => (Toronto, 9., &[Toronto, Joint, Centre, Joint, Toronto]),
            _ => (Tram, 9., &[Tram, Joint, Centre, Joint, Tram]),
        };
    }
    match (year, class) {
        (_, SUBWAY) => {
            let stock = metro(location);
            (stock[0], 19., stock)
        }
        (_, LIGHT_RAIL) => (LightCab, 14., &[LightCab, LightCab]),
        (_, STRADDLE) => (MonoCab, 16., &[MonoCab, Mono, MonoCab]),
        (_, SUSPENDED) => (HangingCab, 12., &[HangingCab, Hanging, HangingCab]),
        (..=1859, _) => (Pioneer, 8., &[Pioneer, Saloon, Saloon, Saloon]),
        (1860..=1910, _) => (
            American,
            14.,
            &[American, Tender, Saloon, Saloon, Saloon, Saloon],
        ),
        (1964.., 5) => (
            Bullet,
            if year < 1992 { 56. } else { 75. },
            &[Bullet, Trailer, Trailer, Trailer, Bullet],
        ),
        (1981.., 2) => (Express, 72., &[Express, Trailer, Trailer, Trailer, Express]),
        (..=1954, _) => (Pacific, 23., &[Pacific, Tender, Coach, Coach, Coach]),
        (_, 3) | (_, 1) if freight || class == 3 => {
            (Hood, 19., &[Hood, Boxcar, Tank, Tank, Boxcar, Boxcar, Tank])
        }
        (_, 4) => (Electric, 39., &[Electric, Coach, Coach, Coach, Coach]),
        _ => (Diesel, 30., &[Diesel, Coach, Coach, Coach]),
    }
}

/// What a train led by `engine` sounds like as it runs (a loop) and as it comes on (a whistle,
/// horn or bell).
fn sounds(engine: Car, tram: bool) -> (crate::audio::Voice, crate::audio::Voice) {
    use crate::audio::{Cue, Voice};
    if tram {
        return (Voice::of(Cue::Tram), Voice::of(Cue::TramBell));
    }
    if engine.funnel().is_some() {
        return (Voice::of(Cue::SteamTrain), Voice::of(Cue::SteamWhistle));
    }
    match engine {
        Diesel | Hood => (Voice::of(Cue::DieselTrain), Voice::of(Cue::TrainHorn)),
        // A high-speed set's horn is higher; metros and monorails hum more quietly.
        Bullet | Express => (
            Voice::pitched(Cue::ElectricTrain, 1.1),
            Voice::pitched(Cue::TrainHorn, 1.15),
        ),
        Electric => (Voice::of(Cue::ElectricTrain), Voice::of(Cue::TrainHorn)),
        _ => (
            Voice::of(Cue::ElectricTrain).at(-4.),
            Voice::pitched(Cue::TrainHorn, 1.2).at(-8.),
        ),
    }
}

#[cfg(test)]
impl Networks<false> {
    pub(super) fn nearby_service(&self, class: u8, eye: Vec3) -> Option<u8> {
        let graph = self.0.get(&route::network(class))?;
        graph.route(eye, None).map(|route| route.class)
    }
}

struct Run {
    root: Entity,
    route: Route,
    nose: f32,
    speed: f32,
    cruise: f32,
    stock: &'static [Car],
    cars: Vec<Entity>,
    rods: Option<(Entity, f32)>,
    smoke: Vec<Entity>,
}

impl Run {
    fn advance(&mut self, dt: f32) {
        let here = self.route.heading(self.nose);
        let turn = (self.route.heading(self.nose + self.speed * 2.) - here).length();
        // Slow on tight bends and brake at the end of the visible line.
        let bend_limit = (2.6 * self.speed / turn.max(0.001)).sqrt();
        let stop_limit = (4. * (self.route.length() - self.nose).max(0.))
            .sqrt()
            .max(2.);
        let target = self.cruise.min(bend_limit).min(stop_limit);
        self.speed += (target - self.speed).clamp(-2. * dt, dt);
        self.nose += self.speed * dt;
    }
    fn place(&self, commands: &mut Commands, time: f32, origin: DVec3, tram: bool) {
        let engine = self.stock[0];
        let (voice, _) = sounds(engine, tram);
        // Chuffs (and motors) quicken with the train, from half rate at a crawl.
        let pace = (self.speed / self.cruise.max(1.)).clamp(0., 1.);
        let rate = if engine.funnel().is_some() {
            0.5 + 0.7 * pace
        } else {
            0.8 + 0.3 * pace
        };
        commands
            .entity(self.root)
            .try_insert(crate::audio::SoundLoop {
                voice: crate::audio::Voice { rate, ..voice },
                at_m: origin + self.route.at(self.nose - engine.length() / 2.).as_dvec3(),
            });
        let mut front = self.nose;
        for (i, (&id, &car)) in self.cars.iter().zip(self.stock).enumerate() {
            let mut pose = self.route.pose(front - car.length() / 2., car.length());
            if i != 0 && car == self.stock[0] {
                pose.rotate_local_y(std::f32::consts::PI);
            }
            commands.entity(id).insert(pose);
            front -= car.length();
        }
        if let Some((id, r)) = self.rods {
            let (s, c) = (-self.nose / r).sin_cos();
            commands.entity(id).insert(Transform::from_translation(
                Vec3::new(c, s, 0.) * (r * 0.54),
            ));
        }
        if let Some(stack) = engine.funnel() {
            for (i, &id) in self.smoke.iter().enumerate() {
                let t = (time * 0.6 + i as f32 / self.smoke.len() as f32).fract();
                let s = self.nose - engine.length() / 2. - t * self.speed * 1.65;
                let p = self.route.pose(s, engine.length()).transform_point(stack);
                let radius = (0.44 + 2.15 * t) * (1. - t.powi(5));
                commands.entity(id).insert(
                    Transform::from_translation(
                        p + Vec3::new(0., t * 5. + (i as f32 * 5.).sin() * t * 0.6, t * t * 2.),
                    )
                    .with_scale(Vec3::new(1.4, 1., 1.1) * radius),
                );
            }
        }
    }
}

// Partition once when the track mesh is built. Each search sees only its
// own edges, including its own budget of 32 nearby starting points.
#[derive(Component, Default)]
pub(super) struct Networks<const TRAM: bool>(BTreeMap<u8, route::Graph<TRAM>>);

impl<const TRAM: bool> Networks<TRAM> {
    pub(super) fn add(&mut self, class: u8, points: Vec<Vec3>) {
        // Streetcar class bytes describe rolling stock and direction, not
        // separate networks. A tram can cross those boundaries on one run.
        let key = if TRAM { 0 } else { route::network(class) };
        self.0.entry(key).or_default().add(class, points);
    }
}

#[derive(Default)]
struct Service {
    run: Option<Run>,
    wait: f32,
    alternate: bool,
}

#[derive(Default)]
pub(super) struct Dispatcher {
    grid: Weak<RegionGrid>,
    parent: Option<Entity>,
    origin: DVec3,
    services: BTreeMap<u8, Service>,
}

struct View<'a> {
    parent: Entity,
    origin: DVec3,
    eye: Vec3,
    year: i32,
    frame: timefly_core::region::frame::RegionFrame,
    time: &'a Time<Virtual>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn drive<const TRAM: bool>(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: Option<Res<FlyState>>,
    tracks: Query<(Entity, &ScatterAnchor, &Networks<TRAM>)>,
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut dispatcher: Local<Dispatcher>,
) {
    let state = &mut *dispatcher;
    let (Some(scene), Some(fly), Ok((parent, anchor, networks))) = (scene, fly, tracks.single())
    else {
        for service in state.services.values_mut() {
            if let Some(old) = service.run.take() {
                commands.entity(old.root).try_despawn();
            }
        }
        *state = default();
        return;
    };
    let year = scene.grid.spec.snapshot.calendar_year().floor() as i32;
    if year < 1825 {
        return;
    }
    let grid = Arc::downgrade(&scene.grid);
    if !state.grid.ptr_eq(&grid) {
        state.services.clear();
        state.grid = grid;
    }
    let view = View {
        parent,
        eye: (fly.pos_m - anchor.local_m).as_vec3(),
        origin: anchor.local_m,
        year,
        frame: scene.grid.spec.frame(),
        time: &time,
    };
    state.update(networks, &view, &mut commands, &mut meshes, &mut materials);
}

impl Dispatcher {
    fn update<const TRAM: bool>(
        &mut self,
        networks: &Networks<TRAM>,
        view: &View,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        // Old roots were children of the retired track entity. Recreate
        // each surviving train at its previous nose position and heading.
        let shift =
            (self.parent != Some(view.parent)).then(|| (self.origin - view.origin).as_vec3());
        if shift.is_some() {
            self.services.retain(|key, _| networks.0.contains_key(key));
            self.parent = Some(view.parent);
            self.origin = view.origin;
        }
        for (&key, graph) in &networks.0 {
            let state = self.services.entry(key).or_default();
            let resume = shift.and_then(|delta| {
                let old = state.run.take()?;
                state.wait = 0.;
                let p = old.route.at(old.nose) + delta;
                let route = graph.route(p, Some((old.route.heading(old.nose), old.route.class)))?;
                Some((route, old.stock, old.speed, old.cruise))
            });
            let dt = view.time.delta_secs();
            if let Some(run) = &mut state.run {
                run.advance(dt);
                if run.nose >= run.route.length()
                    || run.route.at(run.nose).distance(view.eye) > if TRAM { 420. } else { 1200. }
                {
                    commands.entity(run.root).despawn();
                    state.run = None;
                    state.wait = 4.;
                } else {
                    run.place(commands, view.time.elapsed_secs(), view.origin, TRAM);
                }
                continue;
            }
            state.wait -= dt;
            if state.wait > 0. {
                continue;
            }
            let resumed = resume.as_ref().map(|_| ());
            let (route, stock, speed, cruise, nose) =
                if let Some((route, stock, speed, cruise)) = resume {
                    let nose = route.nearest;
                    (route, stock, speed, cruise, nose)
                } else {
                    let Some(route) = graph.route(view.eye, None) else {
                        state.wait = 0.6;
                        continue;
                    };
                    let p = view.origin + route.at(route.nearest).as_dvec3();
                    let (lat, lon) = timefly_core::geo::geo_to_latlon(
                        timefly_core::geo::render_to_geo(view.frame.local_to_dir(p.x, p.z)),
                    );
                    let north_america = lat > 20. && (-168. ..-52.).contains(&lon);
                    let (_, cruise, stock) = service::<TRAM>(
                        view.year,
                        route.class,
                        north_america ^ state.alternate,
                        (lat, lon),
                    );
                    state.alternate = !state.alternate;
                    let nose = route.nearest - cruise * 4.;
                    (route, stock, cruise, cruise, nose)
                };
            let length = stock.iter().map(|c| c.length()).sum::<f32>();
            let root = commands
                .spawn((
                    ChildOf(view.parent),
                    Transform::default(),
                    Visibility::Inherited,
                ))
                .id();
            let mut run = Run {
                root,
                route,
                nose: nose.max(length),
                speed,
                cruise,
                stock,
                cars: Vec::with_capacity(stock.len()),
                rods: None,
                smoke: vec![],
            };
            run.spawn(commands, meshes, materials, view.origin);
            run.place(commands, view.time.elapsed_secs(), view.origin, TRAM);
            // A new train (not one carried over a tile change) whistles or sounds its horn
            // as it comes on.
            if resumed.is_none() {
                let call = crate::audio::SoundAt {
                    voice: sounds(stock[0], TRAM).1,
                    at_m: view.origin + run.route.at(run.nose).as_dvec3(),
                };
                // Only where the sound messages are registered (not in bare test worlds).
                commands.queue(move |world: &mut World| {
                    if let Some(mut calls) =
                        world.get_resource_mut::<Messages<crate::audio::SoundAt>>()
                    {
                        calls.write(call);
                    }
                });
            }
            state.run = Some(run);
        }
    }
}

impl Run {
    fn spawn(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        origin: DVec3,
    ) {
        let root = self.root;
        let stock = self.stock;
        let material = materials.add(StandardMaterial {
            unlit: true,
            ..default()
        });
        let layer = RenderLayers::layer(TERRAIN_LAYER);
        let engine = stock[0];
        let mut built = HashMap::new();
        for &car in stock {
            let (mesh, body) = built.entry(car).or_insert_with(|| {
                let mesh = car.mesh(engine);
                let body = car.body(&mesh);
                (meshes.add(mesh), body)
            });
            self.cars.push(
                commands
                    .spawn((
                        ChildOf(root),
                        Mesh3d(mesh.clone()),
                        body.clone(),
                        TrackOrigin(origin.xz()),
                        MeshMaterial3d(material.clone()),
                        layer.clone(),
                    ))
                    .id(),
            );
        }
        if let Some((mesh, radius)) = engine.rods() {
            let id = commands
                .spawn((
                    ChildOf(self.cars[0]),
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(material),
                    layer.clone(),
                ))
                .id();
            self.rods = Some((id, radius));
        }
        if engine.funnel().is_some() {
            let puff = meshes.add(Sphere::new(1.).mesh().uv(8, 5));
            let vapour = materials.add(StandardMaterial {
                base_color: Color::srgba(0.79, 0.8, 0.82, 0.32),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            });
            for _ in 0..18 {
                self.smoke.push(
                    commands
                        .spawn((
                            ChildOf(root),
                            Mesh3d(puff.clone()),
                            MeshMaterial3d(vapour.clone()),
                            layer.clone(),
                        ))
                        .id(),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_chuffs_and_whistles_diesels_and_electrics_sound_horns_trams_ring() {
        use crate::audio::Cue;
        assert_eq!(
            sounds(Pacific, false),
            (
                crate::audio::Voice::of(Cue::SteamTrain),
                crate::audio::Voice::of(Cue::SteamWhistle)
            )
        );
        assert_eq!(sounds(Hood, false).1.cue, Cue::TrainHorn);
        assert_eq!(sounds(Bullet, false).0.cue, Cue::ElectricTrain);
        assert_eq!(sounds(Pcc, true).1.cue, Cue::TramBell);
        assert!(sounds(Bullet, false).1.rate > sounds(Electric, false).1.rate);
    }

    #[test]
    fn metro_stock_follows_the_survey_and_fits_the_shortest_route() {
        assert_eq!(
            metro((3.09061, 101.74053)),
            &[MetroCab, Metro, Metro, MetroCab]
        );
        for (location, expected) in [
            ((41.88574, -87.62783), ChicagoCab),
            ((40.74766, -73.88370), NewYorkCab),
            ((49.25682, -123.06916), SkyTrainCab),
            ((49.17262, -123.13651), SkyTrainCab),
        ] {
            let (engine, _, stock) = service::<false>(2026, SUBWAY, false, location);
            assert_eq!(engine, expected);
            assert_eq!(stock, &[engine, stock[1], stock[1], engine]);
            assert_ne!(engine, stock[1]);
            assert!(stock.iter().map(|c| c.length()).sum::<f32>() <= route::margin(SUBWAY));
            for car in &stock[..2] {
                let mesh = car.mesh(engine);
                let vertices = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                assert!(
                    vertices
                        .iter()
                        .all(|&[x, y, z]| x.abs() <= car.length() * 0.5 + 0.001
                            && (-0.001..4.).contains(&y)
                            && z.abs() < 1.5)
                );
                assert!(vertices.iter().any(|v| v[1].abs() < 0.001));
            }
            assert_eq!(
                service::<false>(2026, LIGHT_RAIL, false, location).0,
                LightCab
            );
            assert_eq!(service::<true>(2026, 7, false, location).0, Toronto);
        }
    }

    #[test]
    fn simultaneous_trains_move_reanchor_and_retire_independently() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        let tracks = |origin: Vec3| {
            let mut networks = Networks::<false>::default();
            // More mainline edges than the candidate limit, all closer than
            // the elevated metro. Ordinary, freight and electric form one run.
            for i in -500..500 {
                let x = i as f32;
                networks.add(
                    [1, 3, 4][(i + 500) as usize % 3],
                    vec![Vec3::X * x - origin, Vec3::X * (x + 1.) - origin],
                );
            }
            for (i, class) in [SUBWAY, LIGHT_RAIL, STRADDLE, SUSPENDED]
                .into_iter()
                .enumerate()
            {
                let p = Vec3::new(20. + i as f32 * 10., 10., 0.) - origin;
                networks.add(class, vec![p - Vec3::Z * 500., p + Vec3::Z * 500.]);
            }
            networks
        };
        let mut world = World::new();
        let mut meshes = Assets::default();
        let mut materials = Assets::default();
        let mut dispatcher = Dispatcher::default();
        let mut time = Time::<Virtual>::default();
        time.advance_by(std::time::Duration::from_secs(1));
        let mut view = View {
            parent: world.spawn_empty().id(),
            origin: DVec3::ZERO,
            eye: Vec3::Y * 5.,
            year: 2026,
            frame: timefly_core::region::frame::RegionFrame {
                center: geo_to_render(latlon_to_geo(41.88, -87.63)),
            },
            time: &time,
        };
        let mut tick = |world: &mut World,
                        dispatcher: &mut Dispatcher,
                        tracks: &Networks<false>,
                        view: &View| {
            dispatcher.update(
                tracks,
                view,
                &mut world.commands(),
                &mut meshes,
                &mut materials,
            );
            world.flush();
            dispatcher
                .services
                .iter()
                .filter_map(|(&key, state)| {
                    let run = state.run.as_ref()?;
                    for &car in &run.cars {
                        assert!(
                            world
                                .get::<crate::plants::obstacles::mobile::Body>(car)
                                .is_some()
                        );
                        assert_eq!(world.get::<TrackOrigin>(car).unwrap().0, view.origin.xz());
                    }
                    let lead = world.get::<Transform>(run.cars[0]).unwrap();
                    Some((
                        key,
                        (run.stock[0], lead.translation + view.origin.as_vec3()),
                    ))
                })
                .collect::<BTreeMap<_, _>>()
        };
        let initial = tracks(Vec3::ZERO);
        let start = tick(&mut world, &mut dispatcher, &initial, &view);
        assert_eq!(start.len(), 5);
        assert_eq!(start[&SUBWAY].0, ChicagoCab);
        let moved = tick(&mut world, &mut dispatcher, &initial, &view);
        for (key, (_, p)) in start {
            assert!(moved[&key].1.distance(p) > 10.);
        }

        world.despawn(view.parent);
        view.parent = world.spawn_empty().id();
        view.origin = DVec3::X * 410.;
        view.eye -= view.origin.as_vec3();
        let rebuilt = tracks(view.origin.as_vec3());
        let resumed = tick(&mut world, &mut dispatcher, &rebuilt, &view);
        for (key, (engine, p)) in moved {
            assert_eq!(resumed[&key].0, engine);
            assert!(resumed[&key].1.distance(p) < 0.001);
        }

        let metro = dispatcher
            .services
            .get_mut(&SUBWAY)
            .unwrap()
            .run
            .as_mut()
            .unwrap();
        metro.nose = metro.route.length() - 0.1;
        let old = metro.root;
        let remaining = tick(&mut world, &mut dispatcher, &rebuilt, &view);
        assert!(world.get_entity(old).is_err());
        assert_eq!(remaining.len(), 4);
        assert!(remaining[&1].1.distance(resumed[&1].1) > 10.);
        // A track rebuild during the departure delay must not start a second metro early.
        world.despawn(view.parent);
        view.parent = world.spawn_empty().id();
        for _ in 0..3 {
            assert_eq!(tick(&mut world, &mut dispatcher, &rebuilt, &view).len(), 4);
        }
        assert_eq!(tick(&mut world, &mut dispatcher, &rebuilt, &view).len(), 5);
    }

    #[test]
    fn period_and_service_choose_distinct_stock_with_room_on_shortest_route() {
        for (year, class, freight, expected) in [
            (1830, 1, false, Pioneer),
            (1890, 1, true, American),
            (1930, 1, false, Pacific),
            (1963, 5, false, Diesel),
            (1964, 5, false, Bullet),
            (1980, 2, false, Diesel),
            (1981, 2, false, Express),
            (2026, 1, true, Hood),
            (2026, 3, false, Hood),
            (2000, 4, false, Electric),
            (2026, 1, false, Diesel),
            (2026, SUBWAY, true, MetroCab),
            (2026, LIGHT_RAIL, false, LightCab),
            (2026, STRADDLE, true, MonoCab),
            (2026, SUSPENDED, false, HangingCab),
        ] {
            let (engine, speed, stock) = service::<false>(year, class, freight, (0., 0.));
            assert_eq!(engine, expected);
            assert_eq!(stock[0], expected);
            assert_eq!(engine.funnel().is_some(), year < 1955);
            assert_eq!(speed > 50., matches!(engine, Bullet | Express));
            assert!(stock.iter().map(|c| c.length()).sum::<f32>() <= route::margin(class));
            for car in stock {
                assert!(car.mesh(engine).count_vertices() > 100);
            }
        }
    }

    #[test]
    fn streetcar_stock_matches_era_city_and_short_approach() {
        for (year, class, expected) in [
            (1910, 7, Trolley),
            (1950, 7, Pcc),
            (2014, 7, Toronto),
            (2026, 6, Tram),
            (2026, 8, Lisbon),
            (2026, 9, Pcc),
            (2026, 10, StCharles),
            (2026, 11, Canal),
        ] {
            let (engine, speed, stock) = service::<true>(year, class, true, (0., 0.));
            assert_eq!(engine, expected);
            assert_eq!(stock[0], engine);
            assert!((5.0..=9.0).contains(&speed));
            assert!(stock.iter().map(|c| c.length()).sum::<f32>() <= 32.);
            for car in stock {
                assert!(car.funnel().is_none());
                assert!(car.mesh(engine).count_vertices() > 100);
            }
        }
    }

    #[test]
    fn urban_cars_advance_together_with_outward_facing_cabs() {
        let mut world = World::new();
        for class in [SUBWAY, LIGHT_RAIL, STRADDLE, SUSPENDED] {
            let mut graph = Graph::<false>::default();
            let a = Vec3::Y * 8.;
            graph.add(class, vec![a, a + Vec3::X * 500.]);
            let route = graph.route(a + Vec3::X * 200., None).unwrap();
            let (_, cruise, stock) = service::<false>(2026, class, true, (0., 0.));
            let mut run = Run {
                root: Entity::PLACEHOLDER,
                route,
                nose: 200.,
                speed: cruise,
                cruise,
                stock,
                cars: stock.iter().map(|_| world.spawn_empty().id()).collect(),
                rods: None,
                smoke: vec![],
            };
            run.advance(1.);
            run.place(&mut world.commands(), 1., DVec3::ZERO, false);
            world.flush();
            let mut front = 200. + cruise;
            for (i, (&id, car)) in run.cars.iter().zip(stock).enumerate() {
                let pose = world.get::<Transform>(id).unwrap();
                let center = a + Vec3::X * (front - car.length() * 0.5);
                assert!(pose.translation.distance(center) < 0.001);
                assert_eq!(pose.local_x().x < 0., i == stock.len() - 1);
                front -= car.length();
            }
        }
    }

    #[test]
    fn movement_uses_elapsed_time_and_brakes_at_a_dead_end() {
        let mut graph = Graph::<false>::default();
        graph.add(1, vec![Vec3::ZERO, Vec3::X * 1000.]);
        let route = graph.route(Vec3::X * 500., None).unwrap();
        let mut run = Run {
            root: Entity::PLACEHOLDER,
            route,
            nose: 300.,
            speed: 23.,
            cruise: 23.,
            stock: &[Pacific],
            cars: vec![],
            rods: None,
            smoke: vec![],
        };
        run.advance(0.);
        assert_eq!(run.nose, 300.);
        for _ in 0..60 {
            run.advance(1. / 60.);
        }
        assert!((run.nose - 323.).abs() < 0.01);
        run.nose = 900.;
        run.advance(0.25);
        assert!(run.speed < 23. && run.nose > 900.);
    }
}
