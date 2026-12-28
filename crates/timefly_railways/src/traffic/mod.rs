//! Pure railway route graphs, rolling-stock models, and train motion math.
//! The shell wraps [`Networks`] in an ECS component and runs the dispatcher, audio, and spawning.
pub mod models;
pub mod route;

use std::collections::BTreeMap;

use bevy_math::Vec3;
use bevy_transform::components::Transform;
use timefly_core::deep_time::CalendarYear;
pub use timefly_core::transport::stock::{
    ARCHES, ELEVATED, LIGHT_RAIL, MARKS, MOUTH_FIRST, MOUTH_LAST, STRADDLE, SUBWAY, SUSPENDED,
    classes,
};

pub use models::{Car, Model};
pub use route::{Graph, Route};

/// The core's service for a line, as the dispatcher holds it: engine, cruising speed (m/s)
/// and cars.
pub fn service<const TRAM: bool>(
    year: CalendarYear,
    class: u8,
    freight: bool,
    location: (f64, f64),
) -> (Car, f32, &'static [Car]) {
    let service = timefly_core::transport::stock::service(TRAM, year, class, freight, location);
    (service.engine(), service.cruise_mps, service.consist)
}

/// Partition once when the track mesh is built. Each search sees only its
/// own edges, including its own budget of 32 nearby starting points.
#[derive(Default)]
pub struct Networks<const TRAM: bool>(pub BTreeMap<u8, route::Graph<TRAM>>);

impl<const TRAM: bool> Networks<TRAM> {
    pub fn add(&mut self, class: u8, points: Vec<Vec3>) {
        // Streetcar class bytes describe rolling stock and direction, not
        // separate networks. A tram can cross those boundaries on one run.
        let key = if TRAM { 0 } else { route::network(class) };
        self.0.entry(key).or_default().add(class, points);
    }
}

/// The class of an ordinary high-speed line (the Shinkansen has its own gauge).
const HIGH_SPEED: u8 = 2;

impl Networks<false> {
    /// Marks an end of a track of `class` as inside a tunnel.
    pub fn bury(&mut self, class: u8, end: Vec3) {
        if class != 0 {
            let graph = self.0.entry(route::network(class)).or_default();
            graph.bury(end);
        }
    }

    /// Once every track is in: lets high-speed trains run on over ordinary track.
    pub fn finish(&mut self) {
        if let Some(mut fast) = self.0.remove(&HIGH_SPEED) {
            if let Some(ordinary) = self.0.get(&1) {
                fast.invite(ordinary);
            }
            self.0.insert(HIGH_SPEED, fast);
        }
    }

    pub fn nearby_service(&self, class: u8, eye: Vec3) -> Option<u8> {
        let graph = self.0.get(&route::network(class))?;
        graph.route(eye, None).map(|route| route.class)
    }
}

/// How long (s) a train stands at the end of its line before it goes back.
pub const TURNROUND_S: f32 = 20.;
/// How far (m) short of the end it stops.
const BUFFER_M: f32 = 2.;

/// Pure kinematic state of an active train or streetcar along its [`Route`].
pub struct TrainMotion {
    pub route: Route,
    /// Where the engine's front is along the route. The engine stays at this end of the train.
    pub nose: f32,
    pub speed: f32,
    pub cruise: f32,
    pub stock: &'static [Car],
    /// Going back the way it came, the last car leading.
    pub back: bool,
    /// How much longer (s) it stands at the end of the line.
    pub rest: f32,
}

impl TrainMotion {
    pub fn length(&self) -> f32 {
        self.stock.iter().map(|c| c.length()).sum()
    }

    /// The front of the train as it moves, and the way it goes along the route.
    fn lead(&self) -> (f32, f32) {
        if self.back {
            (self.nose - self.length(), -1.)
        } else {
            (self.nose, 1.)
        }
    }

    /// Whether the end it goes toward lies inside a tunnel.
    fn runs_in(&self) -> bool {
        self.route.buried[usize::from(!self.back)]
    }

    /// Whether it has gone into a tunnel, out of sight.
    pub fn gone(&self) -> bool {
        self.runs_in() && self.left() <= 0.
    }

    /// How much track lies ahead of it (m).
    fn left(&self) -> f32 {
        let (lead, _) = self.lead();
        if self.back {
            lead
        } else {
            self.route.length() - lead
        }
    }

    /// Runs on for `dt` seconds. At the end of its line a train stops, stands a while and goes
    /// back; into a tunnel it runs on.
    pub fn advance(&mut self, dt: f32) {
        if self.rest > 0. {
            self.rest -= dt;
            if self.rest > 0. {
                return;
            }
            self.back = !self.back;
        }
        let (lead, way) = self.lead();
        let left = if self.runs_in() {
            f32::INFINITY
        } else {
            self.left() - BUFFER_M
        };
        if left <= 0.05 {
            self.speed = 0.;
            self.rest = TURNROUND_S;
            return;
        }
        let here = self.route.heading(lead);
        let turn = (self.route.heading(lead + way * self.speed * 2.) - here).length();
        // Slow on tight bends and brake at the end of the visible line. The look ahead shrinks
        // with the speed, so a standing train takes its bend at a walk's pace, not at nothing.
        let bend_limit = (2.6 * self.speed / turn.max(0.001)).sqrt().max(2.);
        // It creeps over the last metre, and stops at the end even from a run too fast to brake.
        let stop_limit = (4. * left).sqrt().max(0.4);
        let target = self.cruise.min(bend_limit).min(stop_limit);
        self.speed += (target - self.speed).clamp(-2. * dt, dt);
        self.nose += way * (self.speed * dt).min(left);
    }

    /// World-relative pose of every car in `self.stock`, reversing trailing duplicate cabs.
    pub fn car_poses(&self) -> Vec<Transform> {
        let mut front = self.nose;
        let mut poses = Vec::with_capacity(self.stock.len());
        for (i, &car) in self.stock.iter().enumerate() {
            let mut pose = self.route.pose(front - car.length() / 2., car.length());
            if i != 0 && car == self.stock[0] {
                pose.rotate_local_y(std::f32::consts::PI);
            }
            poses.push(pose);
            front -= car.length();
        }
        poses
    }

    /// Smoke puff transforms for steam engines at elapsed `time`.
    pub fn smoke_poses(&self, time: f32, count: usize) -> Vec<Transform> {
        let engine = self.stock[0];
        let Some(stack) = engine.funnel() else {
            return Vec::new();
        };
        (0..count)
            .map(|i| {
                let t = (time * 0.6 + i as f32 / count as f32).fract();
                // The smoke hangs where the engine was.
                let (_, way) = self.lead();
                let s = self.nose - engine.length() / 2. - way * t * self.speed * 1.65;
                let p = self.route.pose(s, engine.length()).transform_point(stack);
                let radius = (0.44 + 2.15 * t) * (1. - t.powi(5));
                Transform::from_translation(
                    p + Vec3::new(0., t * 5. + (i as f32 * 5.).sin() * t * 0.6, t * t * 2.),
                )
                .with_scale(Vec3::new(1.4, 1., 1.1) * radius)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Car::*;

    #[test]
    fn metro_stock_follows_the_survey_and_fits_the_shortest_route() {
        use bevy_mesh::Mesh;
        use timefly_core::transport::stock::metro;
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
            let (engine, _, stock) = service::<false>(CalendarYear(2026), SUBWAY, false, location);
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
                service::<false>(CalendarYear(2026), LIGHT_RAIL, false, location).0,
                LightCab
            );
            assert_eq!(
                service::<true>(CalendarYear(2026), 7, false, location).0,
                Toronto
            );
        }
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
            let (engine, speed, stock) =
                service::<false>(CalendarYear(year), class, freight, (0., 0.));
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
            let (engine, speed, stock) = service::<true>(CalendarYear(year), class, true, (0., 0.));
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
        for class in [SUBWAY, LIGHT_RAIL, STRADDLE, SUSPENDED] {
            let mut graph = Graph::<false>::default();
            let a = Vec3::Y * 8.;
            graph.add(class, vec![a, a + Vec3::X * 500.]);
            let route = graph.route(a + Vec3::X * 200., None).unwrap();
            let (_, cruise, stock) = service::<false>(CalendarYear(2026), class, true, (0., 0.));
            let mut motion = TrainMotion {
                route,
                nose: 200.,
                speed: cruise,
                cruise,
                stock,
                back: false,
                rest: 0.,
            };
            motion.advance(1.);
            let poses = motion.car_poses();
            let mut front = 200. + cruise;
            for (i, (pose, car)) in poses.iter().zip(stock).enumerate() {
                let center = a + Vec3::X * (front - car.length() * 0.5);
                assert!(pose.translation.distance(center) < 0.001);
                assert_eq!(pose.local_x().x < 0., i == stock.len() - 1);
                front -= car.length();
            }
        }
    }

    #[test]
    fn a_train_stops_at_the_end_of_its_line_and_goes_back() {
        for (dt, cruise) in [(1. / 60., 23.), (0.25, 72.)] {
            let mut graph = Graph::<false>::default();
            graph.add(1, vec![Vec3::ZERO, Vec3::X * 1000.]);
            let route = graph.route(Vec3::X * 500., None).unwrap();
            let mut motion = TrainMotion {
                route,
                nose: 500.,
                speed: cruise,
                cruise,
                stock: &[Diesel, Coach, Coach],
                back: false,
                rest: 0.,
            };
            let (mut stops, mut stood, mut before) = (Vec::new(), 0., motion.car_poses());
            while stops.len() < 2 {
                motion.advance(dt);
                let poses = motion.car_poses();
                for (old, new) in before.iter().zip(&poses) {
                    let step = old.translation.distance(new.translation);
                    assert!(step <= cruise * dt + 0.01, "it jumped {step} m");
                    assert!(old.local_x().dot(*new.local_x()) > 0.999, "it turned about");
                }
                before = poses;
                if motion.speed == 0. {
                    stood += dt;
                } else if stood > 0. {
                    assert!((stood - TURNROUND_S).abs() < 3. * dt, "{stood}");
                    stops.push(if motion.back {
                        motion.nose
                    } else {
                        motion.nose - motion.length()
                    });
                    stood = 0.;
                }
                assert!(!motion.gone());
            }
            assert!((stops[0] - 998.).abs() < 0.2, "{stops:?}");
            assert!((stops[1] - 2.).abs() < 0.2, "{stops:?}");
        }
    }

    #[test]
    fn a_train_runs_on_into_a_tunnel_at_speed() {
        let mut graph = Graph::<false>::default();
        graph.add(1, vec![Vec3::ZERO, Vec3::X * 1000.]);
        graph.bury(Vec3::X * 1000.);
        let route = graph.route(Vec3::X * 500., None).unwrap();
        assert_eq!(route.buried, [false, true]);
        let mut motion = TrainMotion {
            route,
            nose: 900.,
            speed: 23.,
            cruise: 23.,
            stock: &[Pacific],
            back: false,
            rest: 0.,
        };
        while !motion.gone() {
            motion.advance(0.1);
            assert_eq!(motion.speed, 23.);
        }
        assert!(motion.nose >= 1000.);
    }

    #[test]
    fn high_speed_trains_run_on_over_ordinary_track_but_do_not_start_there() {
        let mut networks = Networks::<false>::default();
        networks.add(2, vec![Vec3::ZERO, Vec3::X * 500.]);
        networks.add(4, vec![Vec3::X * 500., Vec3::X * 1500.]);
        networks.finish();
        let route = |key, x: f32| networks.0[&key].route(Vec3::X * x, None);
        assert_eq!(route(2, 250.).unwrap().length(), 1500.);
        let ordinary = route(1, 1000.).unwrap();
        assert_eq!((ordinary.length(), ordinary.class), (1000., 4));
        // The nearest high-speed track, not the ordinary one beside the fly.
        assert!(route(2, 1450.).is_none_or(|r| r.class == 2));
    }

    #[test]
    fn movement_uses_elapsed_time_and_brakes_at_a_dead_end() {
        let mut graph = Graph::<false>::default();
        graph.add(1, vec![Vec3::ZERO, Vec3::X * 1000.]);
        let route = graph.route(Vec3::X * 500., None).unwrap();
        let mut motion = TrainMotion {
            route,
            nose: 300.,
            speed: 23.,
            cruise: 23.,
            stock: &[Pacific],
            back: false,
            rest: 0.,
        };
        motion.advance(0.);
        assert_eq!(motion.nose, 300.);
        for _ in 0..60 {
            motion.advance(1. / 60.);
        }
        assert!((motion.nose - 323.).abs() < 0.01);
        motion.nose = 900.;
        motion.advance(0.25);
        assert!(motion.speed < 23. && motion.nose > 900.);
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        proptest! {
            #[test]
            fn train_motion_advances_monotonically_with_finite_car_poses(
                turn_rates in prop::collection::vec(-0.18f32..0.18, 4..12),
                seg_len in 25.0f32..80.0,
                cruise in 2.0f32..60.0,
                dts in prop::collection::vec(0.005f32..0.2, 1..40),
            ) {
                let mut pts = vec![Vec3::ZERO];
                let mut heading = 0.0f32;
                let mut p = Vec3::ZERO;
                for rate in turn_rates {
                    heading += rate;
                    p += Vec3::new(heading.cos(), 0.0, heading.sin()) * seg_len;
                    pts.push(p);
                }
                let mut graph = Graph::<false>::default();
                graph.add(1, pts);
                let Some(route) = graph.route(Vec3::ZERO, None) else {
                    return Ok(());
                };
                let mut motion = TrainMotion {
                    route,
                    nose: 0.0,
                    speed: 0.0,
                    cruise,
                    stock: &[Pacific],
                    back: false,
                    rest: 0.,
                };
                // From a stand, it starts.
                for dt in dts {
                    let prev_nose = motion.nose;
                    motion.advance(dt);
                    prop_assert!(motion.speed.is_finite() && motion.speed >= 0.0);
                    prop_assert!(motion.nose.is_finite());
                    prop_assert!(motion.back || motion.nose >= prev_nose);
                    let poses = motion.car_poses();
                    prop_assert_eq!(poses.len(), motion.stock.len());
                    for pose in poses {
                        prop_assert!(pose.translation.is_finite());
                        prop_assert!(pose.rotation.is_finite());
                    }
                }
                prop_assert!(motion.nose > 0.0);
                    prop_assert!(motion.speed > 0.0 || motion.rest > 0.0);
            }

            #[test]
            fn graph_never_bridges_incompatible_networks_or_large_vertical_jumps(
                dy in 2.0f32..50.0,
                sign in prop_oneof![Just(1.0f32), Just(-1.0f32)],
                class_a in prop::sample::select(vec![1u8, SUBWAY, LIGHT_RAIL, STRADDLE, SUSPENDED]),
                class_b in prop::sample::select(vec![1u8, SUBWAY, LIGHT_RAIL, STRADDLE, SUSPENDED]),
            ) {
                let mut graph = Graph::<false>::default();
                // Two collinear edges meeting in XY with a vertical jump > 1 m.
                graph.add(class_a, vec![Vec3::new(-300.0, 0.0, 0.0), Vec3::ZERO]);
                graph.add(class_b, vec![Vec3::new(0.0, sign * dy, 0.0), Vec3::new(300.0, sign * dy, 0.0)]);
                let route = graph.route(Vec3::new(-150.0, 0.0, 0.0), None);
                if let Some(r) = route {
                    prop_assert!(r.length() <= 301.0, "bridged jump {dy}: len {}", r.length());
                }
            }
        }
    }
}
