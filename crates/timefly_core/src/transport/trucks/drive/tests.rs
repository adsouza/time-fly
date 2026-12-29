use std::sync::Arc;

use super::*;
use crate::transport::trucks::Stretch;

const RIGHT: Manners = Manners {
    tractor: Tractor::Conventional,
    left: false,
    cruise: [24.6, 27.7],
};

fn road(points: Vec<[f32; 4]>, ramp: bool) -> Stretch {
    Stretch {
        points,
        half_m: if ramp { 3.0 } else { 6.0 },
        lanes: if ramp { 1 } else { 3 },
        two_way: false,
        ramp,
        deck: false,
    }
}

/// A point every 14 m or so of the line `at` from 0 to 1.
fn drawn(n: usize, ramp: bool, at: impl Fn(f32) -> [f32; 3]) -> Stretch {
    let points = (0..=n).map(|k| {
        let [x, y, z] = at(k as f32 / n as f32);
        [x, z, y, y]
    });
    road(points.collect(), ramp)
}

/// A highway 14 km long from west to east over a hill. An exit leaves it at its middle for a
/// road that ends after 600 m, and a slip road from the north joins it 700 m later.
fn network() -> Network {
    let hill = |x: f32| 40.0 * (x / 900.0).cos();
    let main = |from: f32, to: f32| {
        drawn(((to - from) / 14.0) as usize, false, move |t| {
            let x = from + (to - from) * t;
            [x, hill(x), 0.0]
        })
    };
    let exit = drawn(40, true, |t| [600.0 * t, hill(600.0 * t), 200.0 * t * t]);
    let joins = drawn(200, true, |t| {
        let s = 1.0 - t;
        let x = 700.0 - 2_800.0 * s;
        [x, hill(x), -5_000.0 * s * s]
    });
    let roads = [
        main(-7_000.0, 0.0),
        main(0.0, 700.0),
        main(700.0, 7_000.0),
        exit,
        joins,
    ];
    Network::new([((0, 0), Arc::new(roads.to_vec()))].into_iter())
}

const TRUCK: Vehicle = Vehicle::Truck(Tractor::Conventional);

fn world<'a>(net: &'a Network, seen: &'a dyn Fn(DVec3) -> bool) -> World<'a> {
    World {
        net,
        manners: RIGHT,
        most: 40,
        cars: &[],
        most_cars: 0,
        seen,
    }
}

/// The middles of a truck's ends and of its trailer.
fn body(truck: &Truck) -> [DVec3; 3] {
    let (rig, shape) = (truck.rig(), truck.vehicle.shape());
    [
        rig.tractor.at + rig.tractor.ahead * shape.overhang,
        rig.trailer.at,
        rig.trailer.at - rig.trailer.ahead * (shape.length - shape.overhang - shape.pin),
    ]
}

#[test]
fn trucks_keep_to_their_lanes_and_never_take_the_road_that_ends() {
    let net = network();
    let seen = |_: DVec3| true;
    let world = world(&net, &seen);
    let mut fleet = Fleet::new(5);
    let eye = DVec3::new(300.0, 60.0, 0.0);
    let mut before: Vec<(u32, DVec3)> = Vec::new();
    let mut from_the_slip_road = 0;
    for _ in 0..12_000 {
        fleet.step(0.05, eye, &world);
        for truck in &fleet.trucks {
            let at = truck.rig().tractor.at;
            assert!(!(at.x > 60.0 && at.z > 8.0), "on the dead end: {at}");
            if at.z < -20.0 {
                from_the_slip_road += 1;
            } else if at.x > 1_000.0 {
                assert!((at.z - 4.0).abs() < 0.2 || at.z.abs() < 0.2, "{at}");
            }
            match before.iter().find(|b| b.0 == truck.id) {
                Some((_, last)) => assert!(last.distance(at) < 1.5),
                None if before.len() > 20 => assert!(at.distance(eye) > REACH_M - 30.0),
                None => {}
            }
        }
        for (id, last) in &before {
            let gone = fleet.trucks.iter().all(|t| t.id != *id);
            assert!(!gone || last.distance(eye) > REACH_M);
        }
        before = fleet
            .trucks
            .iter()
            .map(|t| (t.id, t.rig().tractor.at))
            .collect();
    }
    assert!(fleet.trucks.len() > 10, "{}", fleet.trucks.len());
    assert!(from_the_slip_road > 1_000);
}

#[test]
fn trucks_never_drive_through_each_other_nor_through_cars() {
    let net = network();
    let seen = |_: DVec3| true;
    let trucks = world(&net, &seen);
    let mixed = World {
        most: 20,
        cars: &[(Kind::Car(Car::Robotaxi), 1.0)],
        most_cars: 20,
        ..world(&net, &seen)
    };
    for (seed, world) in [(0, &trucks), (1, &trucks), (0, &mixed), (1, &mixed)] {
        let mut fleet = Fleet::new(seed);
        for step in 0..6_000 {
            fleet.step(0.1, DVec3::new(300.0, 60.0, 0.0), world);
            for (k, a) in fleet.trucks.iter().enumerate() {
                for b in &fleet.trucks[k + 1..] {
                    let near = body(a)
                        .iter()
                        .any(|p| body(b).iter().any(|q| p.distance(*q) < 2.6));
                    assert!(!near, "seed {seed}, step {step}: {} and {}", a.id, b.id);
                }
            }
        }
    }
}

#[test]
fn cars_come_on_among_the_trucks_and_drive_faster() {
    let net = network();
    let seen = |_: DVec3| true;
    let world = World {
        most: 12,
        cars: &[
            (Kind::Car(Car::Robotaxi), 0.5),
            (Kind::Car(Car::RobotaxiVan), 0.5),
        ],
        most_cars: 9,
        ..world(&net, &seen)
    };
    let mut fleet = Fleet::new(5);
    for _ in 0..600 {
        fleet.step(0.1, DVec3::new(300.0, 60.0, 0.0), &world);
    }
    let (trucks, cars) = (fleet.of(false).count(), fleet.of(true).count());
    assert!(trucks > 6 && trucks <= 12, "{trucks}");
    assert!(cars > 4 && cars <= 9, "{cars}");
    for car in fleet.of(true) {
        let rig = car.rig();
        assert_eq!(rig.tractor, rig.trailer);
    }
    let fastest = |cars| fleet.of(cars).map(Truck::speed).fold(0.0, f64::max);
    assert!(fastest(true) > fastest(false), "{}", fastest(true));
}

#[test]
fn a_truck_on_a_road_that_ends_pulls_up_and_stays_while_it_is_seen() {
    let end = drawn(200, false, |t| [2_000.0 * t, 0.0, 0.0]);
    let net = Network::new([((0, 0), Arc::new(vec![end]))].into_iter());
    let seen = |_: DVec3| true;
    let unseen = |_: DVec3| false;
    let mut fleet = Fleet::new(1);
    let dice = Dice(1);
    let truck = Truck::new((0, TRUCK), (0, 400.0, 0), &world(&net, &seen), &[], dice);
    fleet.trucks.push(truck.unwrap());
    for _ in 0..3_000 {
        fleet.step(0.1, DVec3::new(1_900.0, 5.0, 30.0), &world(&net, &seen));
    }
    let front = body(&fleet.trucks[0])[0];
    assert!((1_960.0..2_000.0).contains(&front.x), "{front}");
    assert!(fleet.trucks[0].speed() < 0.01);
    fleet.step(0.1, DVec3::new(1_900.0, 5.0, 30.0), &world(&net, &unseen));
    assert!(fleet.trucks.is_empty());
}

#[test]
fn a_truck_slows_for_a_tight_loop() {
    let turn = std::f32::consts::PI * 1.5;
    let straight = drawn(60, false, |t| [-840.0 + 840.0 * t, 0.0, 0.0]);
    let bend = move |t: f32| {
        let (s, c) = (turn * t).sin_cos();
        [50.0 * s, 0.0, 50.0 - 50.0 * c]
    };
    let ring = drawn(60, true, bend);
    let away = drawn(60, false, |t| [-50.0, 0.0, 50.0 - 900.0 * t]);
    let net = Network::new([((0, 0), Arc::new(vec![straight, ring, away]))].into_iter());
    let seen = |_: DVec3| true;
    let world = world(&net, &seen);
    let mut truck = Truck::new((0, TRUCK), (0, 60.0, 1), &world, &[], Dice(3)).unwrap();
    let mut slowest = f64::MAX;
    for _ in 0..1_500 {
        truck.step(0.05, &world, &[], &[]);
        let on_ring = truck.rig().tractor.at.z > 10.0;
        slowest = slowest.min(truck.speed());
        assert!(!on_ring || truck.speed() < 12.0, "{}", truck.speed());
    }
    assert!((7.0..10.5).contains(&slowest), "{slowest}");
}

#[test]
fn trucks_come_on_wherever_roads_are_drawn_until_all_are() {
    let main = |[from, to]: [f32; 2]| drawn(100, false, |t| [from + (to - from) * t, 5.0, 0.0]);
    let ends = [[2_000.0, 7_000.0], [0.0, 2_000.0], [-7_000.0, 0.0]];
    let net = |n: usize| {
        let roads = ends[..n].iter().copied().map(main).collect();
        Network::new([((0, 0), Arc::new(roads))].into_iter())
    };
    let seen = |_: DVec3| true;
    let near = |fleet: &Fleet| {
        let trucks = fleet.trucks.iter();
        trucks
            .filter(|t| (-2_000.0..0.0).contains(&t.rig().trailer.at.x))
            .count()
    };
    let mut fleet = Fleet::new(7);
    let mut late = Fleet::new(7);
    for count in 1..=3 {
        let net = net(count);
        for fleet in [&mut fleet, &mut late] {
            fleet.roads_changed();
            (0..40).for_each(|_| fleet.step(0.1, DVec3::ZERO, &world(&net, &seen)));
        }
        if count == 2 {
            // Nothing new for a while: a truck that came on in sight now would pop up.
            let world = world(&net, &seen);
            (0..40).for_each(|_| late.step(0.1, DVec3::ZERO, &world));
        }
    }
    assert!(near(&fleet) > 2, "{} trucks", near(&fleet));
    assert_eq!(near(&late), 0);
}
