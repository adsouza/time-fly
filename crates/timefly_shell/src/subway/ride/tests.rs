use std::sync::Arc;
use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::super::sync;
use super::*;
use crate::application::flight::FlyCarry;
use crate::application::view::Underground;
use crate::fly_camera::FlyState;
use crate::railways::ElevatedLines;
use crate::scene::obstacles::SubwayObstacles;
use crate::scene::obstacles::mobile::Body;
use crate::terrain::tests::scene::{region, scene_app};
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::elevated;
use timefly_core::transport::elevated::decks::Decks;

/// The ground is level at this height (m).
const GROUND_M: f64 = 5.0;
const STEP: Duration = Duration::from_millis(100);

/// A fly at a station, to take the train.
struct Rider {
    app: App,
    places: Vec<(&'static str, DVec2)>,
}

impl Rider {
    /// In the hall `hall` of the underground station `stop`.
    fn at(stop: &str, hall: usize, year: i32) -> Self {
        Self::in_region([40.70, -73.98], stop, hall, year)
    }

    /// The same in the region about `middle`.
    fn in_region(middle: [f64; 2], stop: &str, hall: usize, year: i32) -> Self {
        let station = stations().iter().find(|s| s.stop == stop).expect("a stop");
        let year = CalendarYear(year);
        let grid = region(middle[0], middle[1], year.0, |_, _| GROUND_M as f32);
        let basis = grid.spec.frame().basis();
        let mut app = scene_app(&grid);
        app.init_resource::<Underground>()
            .init_resource::<SubwayObstacles>()
            .init_resource::<FlyCarry>()
            .init_resource::<crate::scene::AdSheet>()
            .init_resource::<FlyState>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
            .add_systems(Update, sync);
        // Only New York has them.
        if let Some(decks) = Decks::new(&basis, year, |_| GROUND_M) {
            app.world_mut().spawn(ElevatedLines {
                decks: Arc::new(decks),
                rails: Arc::default(),
            });
        }
        let site = station.site(&basis).expect("near");
        let hall = &station.halls[hall];
        let [low, high] = hall.platforms[0];
        let p = site.at(hall.point(hall.length_m() / 2.0, (low + high) / 2.0));
        app.world_mut().resource_mut::<FlyState>().pos_m =
            DVec3::new(p.x, GROUND_M - hall.depth + 1.0, p.y);
        let under = stations().iter().filter(|s| s.is_open(year));
        let under = under.flat_map(|s| {
            let Some(site) = s.site(&basis) else {
                return Vec::new();
            };
            let middles = s.halls.iter().map(|h| h.point(h.length_m() / 2.0, 0.0));
            let named = middles.map(|middle| (s.stop.as_str(), site.at(middle)));
            named.collect::<Vec<_>>()
        });
        let raised = elevated::near_by(&basis, year, DVec2::ZERO, 1e5);
        let raised = raised
            .into_iter()
            .map(|(_, s, site)| (s.stop.as_str(), site.anchor));
        let places = under.chain(raised).collect();
        let mut rider = Self { app, places };
        rider.wait_for_the_station();
        rider
    }

    /// The clock stands until the station is laid out and its first trains are drawn, which takes
    /// a busy computer longer: the same trains come first on every run.
    fn wait_for_the_station(&mut self) {
        let start = std::time::Instant::now();
        let mut cars = self.app.world_mut().query::<&Body>();
        let mut ready = |app: &App| {
            let fly = app.world().resource::<FlyState>().pos_m;
            let laid = app.world().resource::<Underground>().stations.contains(fly);
            laid && cars.iter(app.world()).next().is_some()
        };
        while !ready(&self.app) {
            assert!(start.elapsed().as_secs() < 60, "no station with a train");
            self.step();
        }
        let mut clock = self.app.world_mut().resource_mut::<TimeUpdateStrategy>();
        *clock = TimeUpdateStrategy::ManualDuration(STEP);
    }

    fn fly(&self) -> FlyState {
        *self.app.world().resource::<FlyState>()
    }

    fn walls(&self) -> &[Obstacle] {
        &self.app.world().resource::<SubwayObstacles>().cars
    }

    fn aboard(&self) -> bool {
        !self.app.world().resource::<Underground>().car.0.is_empty()
    }

    /// Whether the doors of the car whose middle is by `at` are open: there are lintels over them.
    fn open(&self, at: DVec3) -> bool {
        self.walls().iter().any(|o| match *o {
            Obstacle::OrientedBox {
                centre_m,
                half_m,
                yaw,
            } => {
                let off = Quat::from_rotation_y(-yaw) * (centre_m - at).as_vec3();
                // The next track's trains are farther aside.
                half_m.y < 0.08 && off.z.abs() < 1.6 && off.x.abs() < 10.0
            }
            _ => false,
        })
    }

    /// The middle of its car.
    fn car(&self) -> DVec3 {
        let [a, b] = self.app.world().resource::<Underground>().car.0[0].ends;
        (a + b) / 2.0
    }

    fn step(&mut self) {
        std::thread::sleep(Duration::from_micros(500));
        self.app.update();
        let carry = self.app.world_mut().resource_mut::<FlyCarry>().0.take();
        if let Some(carry) = carry {
            let mut fly = self.app.world_mut().resource_mut::<FlyState>();
            fly.pos_m = carry.pos_m;
            fly.yaw += carry.yaw;
        }
    }

    /// Goes in by the first doors that open, or lets so many trains leave first.
    fn board(&mut self, mut skipped: usize) {
        let mut stands = false;
        for _ in 0..20_000 {
            self.step();
            let floors = self.walls().iter().filter_map(|o| match o {
                // Its floor is as wide as the car, and flat.
                Obstacle::OrientedBox {
                    centre_m, half_m, ..
                } if half_m.y < 0.13 && half_m.x > 5.0 && half_m.z > 1.0 => Some(*centre_m),
                _ => None,
            });
            let floor = floors.min_by(|a, b| a.y.total_cmp(&b.y));
            let floor = floor.filter(|p| self.open(*p));
            if stands && floor.is_none() {
                skipped = skipped.saturating_sub(1);
            }
            stands = floor.is_some();
            if let Some(floor) = floor.filter(|_| skipped == 0) {
                self.app.world_mut().resource_mut::<FlyState>().pos_m = floor + DVec3::Y * 1.2;
                self.step();
                assert!(self.aboard(), "not aboard");
                return;
            }
        }
        panic!("no train opened its doors");
    }

    /// The station it is at.
    fn here(&self) -> &'static str {
        let p = self.fly().pos_m.xz();
        let near = self
            .places
            .iter()
            .min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p)));
        near.expect("a station").0
    }

    /// Rides on until the doors open again: where that is. The train stands until the next station
    /// is laid out, which may be many steps on a busy computer.
    fn ride(&mut self) -> &'static str {
        let start = std::time::Instant::now();
        let mut stood = false;
        let mut last = self.fly();
        let in_time = |i: &usize| *i < 6_000 || start.elapsed().as_secs() < 60;
        for i in (0..).take_while(in_time) {
            self.step();
            let fly = self.fly();
            assert!(self.aboard(), "lost after {i} steps at {}", fly.pos_m);
            let far = fly.pos_m.distance(last.pos_m);
            assert!(far < 60.0, "a leap of {far} m after {i} steps");
            let turn = (fly.yaw - last.yaw).abs();
            // No bend is closer than this (m).
            let bend = far / f64::from(turn);
            assert!(turn < 5e-3 || bend > 20.0, "{bend} m after {i} steps");
            last = fly;
            let open = self.open(self.car());
            if stood && open {
                return self.here();
            }
            stood |= !open;
        }
        panic!("the train never came to a station");
    }
}

/// Under Broadway, and over the valley at 125 Street, whichever way the first train goes.
#[test]
fn a_ride_goes_from_station_to_station_under_the_ground_and_over_it() {
    let way = [
        "108", "109", "110", "111", "112", "113", "114", "115", "116", "117", "118", "119",
    ];
    let at = |stop: &str| way.iter().position(|w| *w == stop);
    let start = at("115").expect("it");
    let mut both = [false; 2];
    // The tracks take turns, so the first three trains go both ways.
    for skipped in 0..3 {
        let mut rider = Rider::at("115", 0, 2026);
        rider.board(skipped);
        assert_eq!(rider.here(), "115");
        let stops: Vec<_> = (0..4).map(|_| rider.ride()).collect();
        let up = at(stops[0]) < Some(start);
        let on: Vec<_> = (1..=4)
            .map(|i| way[if up { start - i } else { start + i }])
            .collect();
        assert_eq!(stops, on);
        both[usize::from(up)] = true;
        // Out by the doors, it stays where it is as the train leaves.
        let out = rider.fly().pos_m + DVec3::Y * 4.0;
        rider.app.world_mut().resource_mut::<FlyState>().pos_m = out;
        for _ in 0..100 {
            rider.step();
            assert!(!rider.aboard());
        }
        assert_eq!(rider.fly().pos_m, out);
        if both == [true; 2] {
            return;
        }
    }
    panic!("all the trains went one way");
}

#[test]
fn a_shuttle_goes_back_and_forth() {
    let station = stations().iter().find(|s| s.stop == "631").expect("it");
    let hall = station.halls.iter().position(|h| h.routes == ["S"]);
    let mut rider = Rider::at("631", hall.expect("the shuttle's"), 1950);
    rider.board(0);
    let stops: Vec<_> = (0..3).map(|_| rider.ride()).collect();
    assert_eq!(stops, ["127", "631", "127"]);
}

/// The Sea Beach line has no station of its own in the table, and turns back at its end.
#[test]
fn a_ride_goes_to_coney_island_and_back() {
    // Its four tracks take turns, and the trains of one of them go there.
    for skipped in 0..4 {
        let mut rider = Rider::at("R41", 0, 2026);
        rider.board(skipped);
        if rider.ride() == "D43" {
            assert_eq!([rider.ride(), rider.ride()], ["R41", "R36"]);
            return;
        }
    }
    panic!("no train went there");
}

#[test]
fn a_ride_ends_with_its_region() {
    let mut rider = Rider::at("F24", 0, 2026);
    rider.board(0);
    rider
        .app
        .world_mut()
        .remove_resource::<crate::region::ActiveRegion>();
    rider.step();
    rider.step();
    assert!(!rider.aboard() && rider.walls().is_empty());
}

#[test]
fn a_long_tunnel_is_cut_short_smoothly() {
    let whole_m = 9_000.0;
    let cut = Cut {
        whole_m,
        gone_m: 1_000.0,
        within_m: [260.0, 740.0],
    };
    assert_eq!((cut.at(0.0), cut.at(260.0)), (0.0, 260.0));
    assert!((cut.at(1_000.0) - whole_m).abs() < 1e-6);
    assert!((cut.at(900.0) - whole_m + 100.0).abs() < 1e-6);
    let mut last = 0.0;
    for i in 1..=1_000 {
        let next = cut.at(f64::from(i));
        assert!(next > last && next - last < 30.0);
        last = next;
    }
    // A short one is as long as it is.
    let short = Cut {
        gone_m: whole_m,
        ..cut
    };
    assert_eq!(short.at(300.0), 300.0);
}

/// The doors along a platform in Beijing are shut while no train stands there. They open with
/// the train's, so that the fly gets aboard, and stay behind as it rides on.
#[test]
fn the_platforms_doors_open_with_the_trains() {
    let mut rider = Rider::in_region([39.93, 116.41], "BJ5-10", 0, 2026);
    // The heights (m) of the screens' parts within the fly's reach.
    let gates = |rider: &Rider| {
        let parts = rider.walls().iter().filter_map(|o| match *o {
            Obstacle::OrientedBox { half_m, .. } => {
                let high = half_m.y * 2.0;
                [2.55f32, 0.45]
                    .iter()
                    .any(|h| (h - high).abs() < 1e-4)
                    .then_some(high)
            }
            _ => None,
        });
        parts.collect::<Vec<_>>()
    };
    let is_shut = |parts: &[f32]| !parts.is_empty() && parts.iter().all(|h| *h > 2.0);
    let mut shut = gates(&rider);
    for _ in 0..1_000 {
        if is_shut(&shut) {
            break;
        }
        rider.step();
        shut = gates(&rider);
    }
    assert!(is_shut(&shut), "{shut:?}");
    rider.board(0);
    let open = gates(&rider);
    let lintels = open.iter().filter(|h| **h < 1.0).count();
    assert!(lintels > 0 && open.len() > shut.len(), "{open:?}");
    let next = rider.ride();
    assert!(["BJ5-09", "BJ5-11"].contains(&next), "{next}");
    assert!(gates(&rider).iter().any(|h| *h < 1.0));
}
