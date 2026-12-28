use super::*;
use crate::transport::buses::london;
use crate::transport::buses::tests::{frame, made_up};

/// Flat ground with roads everywhere.
struct Flat;

impl Roads for Flat {
    fn height_m(&self, _: DVec2, _: DVec2, _: Option<f64>) -> Option<f64> {
        Some(5.0)
    }
}

/// Roads drawn only west of the middle.
struct West;

impl Roads for West {
    fn height_m(&self, at: DVec2, _: DVec2, _: Option<f64>) -> Option<f64> {
        (at.x < 0.0).then_some(0.0)
    }
}

const DT: f64 = 0.05;

/// Drives a fleet about a place in London for `minutes`, handing each step's fleet to `look`.
fn drive_about(lat: f64, lon: f64, minutes: f64, mut look: impl FnMut(&Fleet)) {
    let basis = frame(lat, lon);
    let world = World {
        net: london(),
        basis: &basis,
        roads: &Flat,
    };
    let mut fleet = Fleet::new(7);
    for _ in 0..(minutes * 60.0 / DT) as usize {
        fleet.step(DT, DVec2::ZERO, &world);
        look(&fleet);
    }
}

#[test]
fn buses_fill_london_and_drive_smoothly_forward() {
    let mut before: Vec<(u32, Pose)> = Vec::new();
    let mut turned = std::collections::HashMap::<u32, f64>::new();
    let (mut fewest, mut count) = (usize::MAX, 0.0);
    let mut frames = 0.0;
    drive_about(51.513, -0.1, 6.0, |fleet| {
        frames += 1.0;
        if frames * DT > 8.0 {
            fewest = fewest.min(fleet.buses.len());
        }
        count += fleet.buses.len() as f64;
        let now: Vec<_> = fleet.buses.iter().map(|b| (b.id, b.pose())).collect();
        for (id, pose) in &now {
            assert!(pose.at.is_finite() && pose.ahead.is_normalized());
            assert!((pose.at.y - 5.0).abs() < 1e-9);
            let Some((_, old)) = before.iter().find(|(b, _)| b == id) else {
                continue;
            };
            let moved = pose.at - old.at;
            assert!(moved.length() < 9.5 * DT, "bus {id} jumped {moved}");
            assert!(moved.dot(old.ahead) > -0.01, "bus {id} went backward");
            // Never quicker round than 35 degrees a second.
            let turn = old.ahead.angle_between(pose.ahead);
            assert!(turn < 35f64.to_radians() * DT, "bus {id} spun {turn}");
            let way = old.ahead.truncate_height();
            *turned.entry(*id).or_default() += way.perp_dot(pose.ahead.truncate_height());
        }
        before = now;
    });
    assert!(fewest >= 5, "{fewest}");
    assert!(count / frames > 12.0, "{}", count / frames);
    let corners = turned.values().filter(|t| t.abs() > 1.2).count();
    assert!(corners >= 4, "{corners} of {} turned", turned.len());
}

#[test]
fn buses_never_run_into_one_another() {
    // Oxford Circus, and Pimlico, whose close junctions once locked them together.
    for (lat, lon) in [(51.5155, -0.1417), (51.4952, -0.1441)] {
        let mut most = 0;
        drive_about(lat, lon, 8.0, |fleet| {
            let poses: Vec<_> = fleet.buses.iter().map(Bus::pose).collect();
            most = most.max(poses.len());
            for (k, a) in poses.iter().enumerate() {
                assert!(poses[k + 1..].iter().all(|b| !overlap(a, b)), "{a:?}");
            }
        });
        assert!(most > 15, "{most}");
    }
}

/// Whether two buses' footprints meet, a little inside their sides.
fn overlap(a: &Pose, b: &Pose) -> bool {
    let axes = [a, b].map(|p| {
        let way = p.ahead.truncate_height().normalize();
        [way, way.perp()]
    });
    let half = DVec2::new(LENGTH_M / 2.0 - 0.2, 1.1);
    let between = (b.at - a.at).truncate_height();
    axes.iter().flatten().all(|axis| {
        let reach: f64 = axes
            .iter()
            .map(|[l, w]| l.dot(*axis).abs() * half.x + w.dot(*axis).abs() * half.y)
            .sum();
        between.dot(*axis).abs() < reach
    })
}

#[test]
fn buses_pull_up_at_stops_and_red_lights_and_go_on() {
    let mut stood: std::collections::HashMap<u32, f64> = Default::default();
    let (mut at_stops, mut at_reds, mut greens) = (0, 0, 0);
    let mut longest: f64 = 0.0;
    let mut ahead: std::collections::HashMap<u32, Option<Halt>> = Default::default();
    drive_about(51.513, -0.1, 8.0, |fleet| {
        for bus in &fleet.buses {
            let s = stood.entry(bus.id).or_default();
            *s = if bus.speed() < 0.05 { *s + DT } else { 0.0 };
            longest = longest.max(*s);
            let next = bus.halts.front().cloned();
            let was = ahead.insert(bus.id, next.clone()).flatten();
            let Some(was) = was.filter(|w| Some(w.mark()) != next.as_ref().map(Halt::mark)) else {
                continue;
            };
            match was {
                Halt::Stop { .. } => {
                    at_stops += 1;
                    assert!(bus.speed() < 0.3, "drove past a stop");
                }
                Halt::Gate(gate) => {
                    for light in fleet.lights.seen(&gate.lights) {
                        assert!(
                            matches!(light, Light::Green | Light::Amber),
                            "drove at {light:?}"
                        );
                        greens += 1;
                    }
                    at_reds += usize::from(gate.mind.is_some_and(|m| m.wait < 0.0));
                }
            }
        }
    });
    assert!(
        at_stops > 20 && at_reds > 10 && greens > at_reds,
        "{at_stops} {at_reds} {greens}"
    );
    assert!(longest < 90.0, "a bus stood for {longest} s");
}

#[test]
fn a_bus_keeps_left_and_swings_out_for_a_left_turn() {
    // East, then left (north), then left again round a square.
    let square: [&[[f64; 2]]; 4] = [
        &[[0.0, 0.0], [200.0, 0.0]],
        &[[200.0, 0.0], [200.0, -200.0]],
        &[[200.0, -200.0], [0.0, -200.0]],
        &[[0.0, -200.0], [0.0, 0.0]],
    ];
    let streets: Vec<_> = (0..4u32)
        .map(|k| (k, (k + 1) % 4, false, square[k as usize]))
        .collect();
    let net = made_up(&streets);
    let basis = frame(51.5, 0.0);
    let world = World {
        net: &net,
        basis: &basis,
        roads: &Flat,
    };
    let run = net.near(51.5, 0.0, 10.0)[0];
    let mut bus = Bus::new(0, run, 60.0, &world, Dice(1)).unwrap();
    let mut lights = Lights::default();
    let mut slowest = f64::MAX;
    let mut laps = 0;
    for _ in 0..(150.0 / DT) as usize {
        let mut traffic = Traffic {
            lights: &mut lights,
            taken: vec![],
            stood_in: vec![],
            in_hand: vec![],
            tickets: &mut 0,
            others: vec![],
            standing: vec![],
        };
        let before = bus.pose().at;
        bus.step(DT, &world, &mut traffic);
        let pose = bus.pose();
        let at = pose.at.truncate_height();
        slowest = slowest.min(bus.speed());
        laps += usize::from(before.x < 100.0 && at.x >= 100.0);
        if (60.0..170.0).contains(&at.x) && at.y > -20.0 {
            // Eastbound, so north of the middle: on the left.
            assert!((-2.75..-2.6).contains(&at.y), "{at}");
        }
        // The kerb's corner stays outside the bus.
        let way = pose.ahead.truncate_height();
        let corner = DVec2::new(195.5, -4.5) - at;
        let clear = corner.dot(way).abs() > LENGTH_M / 2.0 || corner.perp_dot(way).abs() > 1.27;
        assert!(clear, "over the kerb at {at}");
    }
    assert_eq!(laps, 2);
    assert!((1.5..4.0).contains(&slowest), "{slowest}");
}

#[test]
fn buses_keep_to_the_roads_that_are_drawn() {
    let basis = frame(51.513, -0.1);
    let world = World {
        net: london(),
        basis: &basis,
        roads: &West,
    };
    let mut fleet = Fleet::new(3);
    let mut seen = 0;
    for _ in 0..(120.0 / DT) as usize {
        fleet.step(DT, DVec2::ZERO, &world);
        for bus in &fleet.buses {
            seen += 1;
            assert!(bus.pose().at.x < 12.0);
        }
    }
    assert!(seen > 0);
    // Far from London there are no streets, and so no buses.
    fleet.step(DT, DVec2::splat(80_000.0), &world);
    assert!(fleet.buses.is_empty());
}

#[test]
fn a_long_frame_moves_them_no_more_than_a_second() {
    let basis = frame(51.513, -0.1);
    let world = World {
        net: london(),
        basis: &basis,
        roads: &Flat,
    };
    let mut fleet = Fleet::new(3);
    for _ in 0..40 {
        fleet.step(0.1, DVec2::ZERO, &world);
    }
    assert!(fleet.buses.len() > 5);
    let before: Vec<_> = fleet.buses.iter().map(|b| (b.id, b.pose().at)).collect();
    fleet.step(30.0, DVec2::ZERO, &world);
    for (id, at) in before {
        if let Some(bus) = fleet.buses.iter().find(|b| b.id == id) {
            assert!(bus.pose().at.distance(at) < 10.0);
        }
    }
}

#[test]
fn close_junctions_are_one_and_stops_move_clear_of_them() {
    let gate = |stop, clear| {
        Halt::Gate(Gate {
            stop,
            clear,
            places: vec![DVec2::new(stop as f64, 0.0)],
            lights: vec![],
            mind: None,
        })
    };
    let stop = |mark| Halt::Stop { mark, wait: 1.0 };
    let laid = |added: Vec<Halt>| {
        let mut halts = VecDeque::new();
        for h in added {
            track::add_halt(&mut halts, h);
        }
        halts.iter().map(Halt::mark).collect::<Vec<_>>()
    };
    assert_eq!(
        laid(vec![gate(10, 20), gate(25, 35), gate(60, 70)]),
        [10, 60]
    );
    assert_eq!(
        laid(vec![gate(10, 20), stop(22), gate(60, 70)]),
        [10, 32, 60]
    );
    // No room for the stop between them.
    assert_eq!(laid(vec![gate(10, 20), stop(22), gate(31, 40)]), [10]);
}
