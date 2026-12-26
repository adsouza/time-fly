//! ECS dispatcher, audio, and mesh spawning around [`timefly_railways::traffic`].
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, Weak},
};

use bevy::{camera::visibility::RenderLayers, math::DVec3, prelude::*};
use timefly_core::deep_time::CalendarYear;
use timefly_core::discoveries::Find;
use timefly_core::region::grid::RegionGrid;
#[cfg(test)]
pub(super) use timefly_railways::traffic::{
    ARCHES, ELEVATED, LIGHT_RAIL, STRADDLE, SUBWAY, SUSPENDED,
};
use timefly_railways::traffic::{
    Car::{self, *},
    Model, Networks as InnerNetworks, TrainMotion, service,
};

use super::ScatterAnchor;
use crate::application::flight::FlyEye;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::mobile::TrackOrigin;
use crate::spotting::Spottable;
use crate::terrain::TerrainScene;

fn car_body(car: Car, mesh: &Mesh) -> crate::scene::obstacles::mobile::Body {
    crate::scene::obstacles::mobile::Body::grouped::<9>(mesh, |p| car.body_group(p))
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

#[derive(Component, Deref, DerefMut)]
pub(super) struct Networks<const TRAM: bool>(pub(super) InnerNetworks<TRAM>);

struct Run {
    root: Entity,
    motion: TrainMotion,
    cars: Vec<Entity>,
    rods: Option<(Entity, f32)>,
    smoke: Vec<Entity>,
}

impl Run {
    fn place(&self, commands: &mut Commands, time: f32, origin: DVec3, tram: bool) {
        let engine = self.motion.stock[0];
        let (voice, _) = sounds(engine, tram);
        // Chuffs (and motors) quicken with the train, from half rate at a crawl.
        let pace = (self.motion.speed / self.motion.cruise.max(1.)).clamp(0., 1.);
        let rate = if engine.funnel().is_some() {
            0.5 + 0.7 * pace
        } else {
            0.8 + 0.3 * pace
        };
        commands
            .entity(self.root)
            .try_insert(crate::audio::SoundLoop {
                voice: crate::audio::Voice { rate, ..voice },
                at_m: origin
                    + self
                        .motion
                        .route
                        .at(self.motion.nose - engine.length() / 2.)
                        .as_dvec3(),
            });
        for (&id, pose) in self.cars.iter().zip(self.motion.car_poses()) {
            commands.entity(id).insert(pose);
        }
        if let Some((id, r)) = self.rods {
            let (s, c) = (-self.motion.nose / r).sin_cos();
            commands.entity(id).insert(Transform::from_translation(
                Vec3::new(c, s, 0.) * (r * 0.54),
            ));
        }
        for (&id, pose) in self
            .smoke
            .iter()
            .zip(self.motion.smoke_poses(time, self.smoke.len()))
        {
            commands.entity(id).insert(pose);
        }
    }

    fn spawn(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        origin: DVec3,
    ) {
        let root = self.root;
        let stock = self.motion.stock;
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
                let body = car_body(car, &mesh);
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
        if let Some(find) = Find::train(engine) {
            // Seen from its side, a train is known by its engine.
            let spottable = Spottable::new(find, engine.length());
            commands.entity(self.cars[0]).insert(spottable);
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
    year: CalendarYear,
    frame: timefly_core::region::frame::RegionFrame,
    time: &'a Time<Virtual>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn drive<const TRAM: bool>(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    tracks: Query<(Entity, &ScatterAnchor, &Networks<TRAM>)>,
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut dispatcher: Local<Dispatcher>,
) {
    let fly = fly.spot();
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
    let year = scene.grid.spec.snapshot.year();
    if year < timefly_core::transport::FIRST_TRAINS {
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
        networks: &InnerNetworks<TRAM>,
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
                let p = old.motion.route.at(old.motion.nose) + delta;
                let route = graph.route(
                    p,
                    Some((
                        old.motion.route.heading(old.motion.nose),
                        old.motion.route.class,
                    )),
                )?;
                Some((route, old.motion.stock, old.motion.speed, old.motion.cruise))
            });
            let dt = view.time.delta_secs();
            if let Some(run) = &mut state.run {
                run.motion.advance(dt);
                if run.motion.nose >= run.motion.route.length()
                    || run.motion.route.at(run.motion.nose).distance(view.eye)
                        > if TRAM { 420. } else { 1200. }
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
                motion: TrainMotion {
                    route,
                    nose: nose.max(length),
                    speed,
                    cruise,
                    stock,
                },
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
                    at_m: view.origin + run.motion.route.at(run.motion.nose).as_dvec3(),
                };
                crate::audio::play_at(commands, call);
            }
            state.run = Some(run);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};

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
    fn individual_cars_cover_the_cabin_but_leave_the_track_ahead_open() {
        for (car, engine) in [
            (Coach, Diesel),
            (Lisbon, Lisbon),
            (Joint, Toronto),
            (Centre, Tram),
            (Pacific, Pacific),
            (Chicago, ChicagoCab),
            (NewYork, NewYorkCab),
            (SkyTrain, SkyTrainCab),
            (Metro, MetroCab),
            (LightCab, LightCab),
            (Mono, MonoCab),
            (Hanging, HangingCab),
        ] {
            let mut body = car_body(car, &car.mesh(engine));
            let mut boxes = vec![];
            body.publish(default(), GlobalTransform::IDENTITY, 0., &mut boxes);
            let hit = |x, y| boxes.iter().any(|o| o.holds(DVec3::new(x, y, 0.), 0.1));
            assert!(hit(0., if car == Hanging { -2. } else { 1.8 }), "{car:?}");
            assert!(!hit(f64::from(car.length()) / 2. + 1., 1.8), "{car:?}");
            assert!(!hit(0., 8.), "{car:?}");
        }
    }

    #[test]
    fn simultaneous_trains_move_reanchor_and_retire_independently() {
        let tracks = |origin: Vec3| {
            let mut networks = InnerNetworks::<false>::default();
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
            year: CalendarYear(2026),
            frame: timefly_core::region::frame::RegionFrame {
                center: geo_to_render(latlon_to_geo(41.88, -87.63)),
            },
            time: &time,
        };
        let mut tick = |world: &mut World,
                        dispatcher: &mut Dispatcher,
                        tracks: &InnerNetworks<false>,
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
                                .get::<crate::scene::obstacles::mobile::Body>(car)
                                .is_some()
                        );
                        assert_eq!(world.get::<TrackOrigin>(car).unwrap().0, view.origin.xz());
                    }
                    let lead = world.get::<Transform>(run.cars[0]).unwrap();
                    Some((
                        key,
                        (
                            run.motion.stock[0],
                            lead.translation + view.origin.as_vec3(),
                        ),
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
        metro.motion.nose = metro.motion.route.length() - 0.1;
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
}
