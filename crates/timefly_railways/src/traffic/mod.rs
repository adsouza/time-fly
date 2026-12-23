//! Pure railway route graphs, rolling-stock models, and train motion math.
//! The shell wraps [`Networks`] in an ECS component and runs the dispatcher, audio, and spawning.
pub mod models;
pub mod route;

use std::collections::BTreeMap;

use bevy_math::Vec3;
use bevy_transform::components::Transform;
use timefly_core::deep_time::CalendarYear;
pub use timefly_core::transport::stock::{
    ARCHES, ELEVATED, LIGHT_RAIL, STRADDLE, SUBWAY, SUSPENDED, classes,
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

impl Networks<false> {
    pub fn nearby_service(&self, class: u8, eye: Vec3) -> Option<u8> {
        let graph = self.0.get(&route::network(class))?;
        graph.route(eye, None).map(|route| route.class)
    }
}

/// Pure kinematic state of an active train or streetcar along its [`Route`].
pub struct TrainMotion {
    pub route: Route,
    pub nose: f32,
    pub speed: f32,
    pub cruise: f32,
    pub stock: &'static [Car],
}

impl TrainMotion {
    pub fn advance(&mut self, dt: f32) {
        let here = self.route.heading(self.nose);
        let turn = (self.route.heading(self.nose + self.speed * 2.) - here).length();
        // Slow on tight bends and brake at the end of the visible line. The look ahead shrinks
        // with the speed, so a standing train takes its bend at a walk's pace, not at nothing.
        let bend_limit = (2.6 * self.speed / turn.max(0.001)).sqrt().max(2.);
        let stop_limit = (4. * (self.route.length() - self.nose).max(0.))
            .sqrt()
            .max(2.);
        let target = self.cruise.min(bend_limit).min(stop_limit);
        self.speed += (target - self.speed).clamp(-2. * dt, dt);
        self.nose += self.speed * dt;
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
                let s = self.nose - engine.length() / 2. - t * self.speed * 1.65;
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
                };
                // From a stand, it starts.
                for dt in dts {
                    let prev_nose = motion.nose;
                    motion.advance(dt);
                    prop_assert!(motion.speed.is_finite() && motion.speed >= 0.0);
                    prop_assert!(motion.nose.is_finite() && motion.nose >= prev_nose);
                    let poses = motion.car_poses();
                    prop_assert_eq!(poses.len(), motion.stock.len());
                    for pose in poses {
                        prop_assert!(pose.translation.is_finite());
                        prop_assert!(pose.rotation.is_finite());
                    }
                }
                prop_assert!(motion.nose > 0.0 && motion.speed > 0.0);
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
