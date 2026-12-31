use super::*;
use crate::deep_time::{CalendarYear, PRESENT_YEAR_CE};
use crate::region::frame::RegionFrame;
use crate::transport::buses::Town;
use crate::transport::buses::kinds::Mix;
use crate::transport::buses::tests::made_up;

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

/// Roads everywhere, with no traffic lights drawn.
pub(super) struct Unlit;

impl Roads for Unlit {
    fn height_m(&self, _: DVec2, _: DVec2, _: Option<f64>) -> Option<f64> {
        Some(5.0)
    }
    fn lit(&self, _: DVec2) -> Option<bool> {
        Some(false)
    }
}

const DT: f64 = 0.05;
const TODAY: Mix = &[(Kind::LowFloor, 1.0)];

/// Drives a fleet about a place in London for `minutes`, handing each step's fleet to `look`.
fn drive_about(lat: f64, lon: f64, minutes: f64, look: impl FnMut(&Fleet)) {
    drive_in((Town::London, TODAY), &Flat, [lat, lon, minutes], look);
}

/// The same in any town, with the buses of `mix`, on `roads`.
fn drive_in(
    (town, mix): (Town, Mix),
    roads: &impl Roads,
    [lat, lon, minutes]: [f64; 3],
    mut look: impl FnMut(&Fleet),
) {
    let basis = RegionFrame::at(lat, lon).basis();
    let world = World {
        net: town.streets(),
        basis: &basis,
        roads,
    };
    let mut fleet = Fleet::new(7, mix, town.most());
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
    let between = (b.at - a.at).truncate_height();
    axes.iter().flatten().all(|axis| {
        let reach: f64 = axes
            .iter()
            .zip([a, b])
            .map(|([l, w], p)| {
                l.dot(*axis).abs() * (p.length_m / 2.0 - 0.2) + w.dot(*axis).abs() * 1.1
            })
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
    let basis = RegionFrame::at(51.5, 0.0).basis();
    let world = World {
        net: &net,
        basis: &basis,
        roads: &Flat,
    };
    let run = net.near(51.5, 0.0, 10.0)[0];
    let mut bus = Bus::new((0, Kind::LowFloor), (run, 60.0), &world, Dice(1)).unwrap();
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
            riders: &[],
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
        let clear =
            corner.dot(way).abs() > pose.length_m / 2.0 || corner.perp_dot(way).abs() > 1.27;
        assert!(clear, "over the kerb at {at}");
    }
    assert_eq!(laps, 2);
    assert!((1.5..4.0).contains(&slowest), "{slowest}");
}

#[test]
fn buses_keep_to_the_roads_that_are_drawn() {
    let basis = RegionFrame::at(51.513, -0.1).basis();
    let world = World {
        net: Town::London.streets(),
        basis: &basis,
        roads: &West,
    };
    let mut fleet = Fleet::new(3, TODAY, 26);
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
    let basis = RegionFrame::at(51.513, -0.1).basis();
    let world = World {
        net: Town::London.streets(),
        basis: &basis,
        roads: &Flat,
    };
    let mut fleet = Fleet::new(3, TODAY, 26);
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
            track::add_halt(&mut halts, h, 10.9);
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

#[test]
fn the_buses_of_every_age_drive_without_running_into_one_another() {
    for year in [1857, 1900, 1929, 1974, 1991] {
        let mix = Town::London.buses(CalendarYear(year));
        let quickest = mix.iter().map(|m| m.0.build().cruise[1]);
        let quickest = quickest.fold(0.0, f64::max);
        let mut met = std::collections::HashSet::new();
        let (mut most, mut gone) = (0, 0.0_f64);
        let mut before: Vec<(u32, DVec3)> = Vec::new();
        drive_in((Town::London, mix), &Unlit, [51.513, -0.1, 4.0], |fleet| {
            most = most.max(fleet.buses.len());
            for (k, bus) in fleet.buses.iter().enumerate() {
                met.insert(bus.kind);
                assert!(bus.speed() <= quickest);
                let pose = bus.pose();
                assert_eq!(pose.length_m, bus.kind.build().length_m);
                let clear = |b: &Bus| !overlap(&pose, &b.pose());
                assert!(fleet.buses[k + 1..].iter().all(clear), "{year} {pose:?}");
                if let Some((_, old)) = before.iter().find(|(id, _)| *id == bus.id) {
                    gone += pose.at.distance(*old);
                }
            }
            before = fleet.buses.iter().map(|b| (b.id, b.pose().at)).collect();
        });
        assert!(most > 12, "{year}: {most}");
        assert_eq!(met.len(), mix.len(), "{year}");
        assert!(gone > 4_000.0, "{year}: {gone}");
    }
}

#[test]
fn no_light_changes_where_none_is_drawn_and_no_bus_drives_before_there_were_any() {
    let horses = Town::London.buses(CalendarYear(1857));
    drive_in(
        (Town::London, horses),
        &Unlit,
        [51.513, -0.1, 1.0],
        |fleet| {
            assert_eq!(fleet.lights.changes, 0);
        },
    );
    let none = Town::London.buses(CalendarYear(1820));
    drive_in((Town::London, none), &Flat, [51.513, -0.1, 0.5], |fleet| {
        assert!(fleet.buses.is_empty());
    });
}

#[test]
fn horses_go_before_their_bus_and_turn_first() {
    let mix = Town::London.buses(CalendarYear(1900));
    let mut sharpest = 1.0_f64;
    drive_in((Town::London, mix), &Unlit, [51.513, -0.1, 2.0], |fleet| {
        for bus in &fleet.buses {
            let (pose, team) = (bus.pose(), bus.team().unwrap());
            // The pivot is under the bus, `front_m` from its front.
            let pivot = pose.at + pose.ahead * (pose.length_m / 2.0 - team.length_m);
            assert!(pivot.distance(team.at) < 1e-6);
            sharpest = sharpest.min(team.ahead.dot(pose.ahead));
        }
    });
    // They never fold back against the bus, but they do turn from it.
    assert!((0.3..0.97).contains(&sharpest), "{sharpest}");
    drive_about(51.513, -0.1, 0.1, |fleet| {
        assert!(fleet.buses.iter().all(|b| b.team().is_none()));
    });
}

#[test]
fn karachis_minibuses_race_and_halt_anywhere_along_the_road() {
    let mix = &[(Kind::Minibus, 1.0)];
    // The old town and Tariq Road.
    for (lat, lon) in [(24.855, 67.005), (24.875, 67.06)] {
        let mut stood = std::collections::HashMap::<u32, f64>::new();
        let (mut quickest, mut longest, mut halts) = (0.0_f64, 0.0_f64, 0);
        drive_in((Town::Karachi, mix), &Flat, [lat, lon, 8.0], |fleet| {
            for (k, bus) in fleet.buses.iter().enumerate() {
                quickest = quickest.max(bus.speed());
                let s = stood.entry(bus.id).or_default();
                let stands = bus.speed() < 0.05;
                halts += usize::from(stands && *s == 0.0);
                *s = if stands { *s + DT } else { 0.0 };
                longest = longest.max(*s);
                let pose = bus.pose();
                let clear = |b: &Bus| !overlap(&pose, &b.pose());
                assert!(fleet.buses[k + 1..].iter().all(clear), "{pose:?}");
            }
        });
        assert!(quickest > 11.0, "{quickest}");
        // Few stops are mapped there.
        assert!(halts > 60, "{halts}");
        assert!(longest < 90.0, "a bus stood for {longest} s");
    }
}

#[test]
fn rickshaws_weave_among_karachis_minibuses_and_touch_none() {
    let mix = Town::Karachi.buses(CalendarYear::PRESENT);
    let (mut trikes, mut buses, mut quickest) = (0, 0, 0.0_f64);
    let mut stood = std::collections::HashMap::<u32, f64>::new();
    drive_in(
        (Town::Karachi, mix),
        &Flat,
        [24.855, 67.005, 6.0],
        |fleet| {
            for (k, bus) in fleet.buses.iter().enumerate() {
                if matches!(bus.kind, Kind::Trike(..)) {
                    trikes += 1;
                    quickest = quickest.max(bus.speed());
                } else {
                    buses += 1;
                }
                let s = stood.entry(bus.id).or_default();
                *s = if bus.speed() < 0.05 { *s + DT } else { 0.0 };
                assert!(*s < 90.0, "{:?} stood for {s} s", bus.kind);
                let pose = bus.pose();
                let clear = |b: &Bus| !overlap(&pose, &b.pose());
                assert!(fleet.buses[k + 1..].iter().all(clear), "{pose:?}");
            }
        },
    );
    assert!(trikes * 3 > buses && buses * 3 > trikes, "{trikes} {buses}");
    assert!(quickest > 8.0, "{quickest}");
}

#[test]
fn new_yorks_ambulances_keep_right_and_those_on_a_call_stop_for_nothing() {
    let mix = &[(Kind::Fdny, 1.0)];
    let (lat, lon) = (40.7549, -73.984);
    let basis = RegionFrame::at(lat, lon).basis();
    let net = Town::NewYork.streets();
    let streets: Vec<(bool, Vec<DVec2>)> = net
        .near(lat, lon, 1_000.0)
        .into_iter()
        .map(|run| (net.turned(run).is_some(), net.path(run, &basis).unwrap()))
        .collect();
    // How far to the right of the middle of the nearest two-way street along `way` it is.
    let right = |at: DVec2, way: DVec2| {
        let segments = streets
            .iter()
            .flat_map(|(both, path)| path.windows(2).map(move |p| (*both, p[0], p[1] - p[0])));
        segments
            .filter(|(_, _, along)| along.normalize().dot(way).abs() > 0.98)
            .map(|(both, from, along)| {
                let t = ((at - from).dot(along) / along.length_squared()).clamp(0.0, 1.0);
                (both, at - (from + along * t))
            })
            .min_by(|a, b| a.1.length().total_cmp(&b.1.length()))
            .filter(|(both, off)| *both && off.length() < 6.0)
            .map(|(_, off)| off.dot(way.perp()))
    };
    let (mut on_right, mut on_left) = (0, 0);
    let (mut called, mut calm) = ([0.0, 0.0], [0.0, 0.0]);
    drive_in((Town::NewYork, mix), &Flat, [lat, lon, 4.0], |fleet| {
        for bus in &fleet.buses {
            let pose = bus.pose();
            let way = pose.ahead.truncate_height().normalize();
            match right(pose.at.truncate_height(), way) {
                Some(m) if m > 0.5 => on_right += 1,
                Some(m) if m < -0.5 => on_left += 1,
                _ => {}
            }
            let tally = if bus.on_call() {
                &mut called
            } else {
                &mut calm
            };
            tally[0] += DT;
            tally[1] += f64::from(u8::from(bus.speed() < 0.05)) * DT;
        }
    });
    assert!(
        on_right > 1_000 && on_left * 20 < on_right,
        "{on_right} {on_left}"
    );
    assert!(called[0] > 60.0 && calm[0] > 60.0, "{called:?} {calm:?}");
    assert!(called[1] < called[0] * 0.05, "{called:?}");
    assert!(calm[1] > calm[0] * 0.05, "{calm:?}");
}

#[test]
fn new_yorks_cabs_fill_its_avenues_and_never_run_into_one_another() {
    // Times Square, and Wall Street's narrow lanes.
    for (year, lat, lon) in [(1974, 40.757, -73.985), (PRESENT_YEAR_CE, 40.707, -74.01)] {
        let mix = Town::NewYork.buses(CalendarYear(year));
        let mut stood = std::collections::HashMap::<u32, f64>::new();
        let (mut quickest, mut longest, mut most) = (0.0_f64, 0.0_f64, 0);
        let mut corners = std::collections::HashSet::new();
        drive_in((Town::NewYork, mix), &Flat, [lat, lon, 6.0], |fleet| {
            most = most.max(fleet.buses.len());
            for (k, cab) in fleet.buses.iter().enumerate() {
                quickest = quickest.max(cab.speed());
                let s = stood.entry(cab.id).or_default();
                *s = if cab.speed() < 0.05 { *s + DT } else { 0.0 };
                longest = longest.max(*s);
                let pose = cab.pose();
                let clear = |b: &Bus| !overlap(&pose, &b.pose());
                assert!(fleet.buses[k + 1..].iter().all(clear), "{year} {pose:?}");
                let way = pose.ahead.truncate_height();
                corners.insert((cab.id, (way.to_angle() * 2.0).round() as i32));
            }
        });
        assert!(most > 15, "{year}: {most}");
        assert!(quickest > 9.0, "{year}: {quickest}");
        assert!(longest < 90.0, "{year}: a cab stood for {longest} s");
        assert!(corners.len() > 2 * stood.len(), "{year}: they hardly turn");
    }
}

/// A road from side to side of a stretch, `from` to `to` metres north of a line running east.
struct Lying {
    from: f64,
    to: f64,
}

impl Roads for Lying {
    fn height_m(&self, at: DVec2, way: DVec2, _: Option<f64>) -> Option<f64> {
        let across = -at.y;
        ((self.from..=self.to).contains(&across) && way.x.abs() > 0.8).then_some(0.0)
    }
}

/// London's dated streets, as they ran before they were split in two or moved: a bus keeps to
/// the left of the road there is.
#[test]
fn a_bus_moves_over_to_the_road_that_is_drawn() {
    let east = |from, to| aside_m(DVec2::ZERO, DVec2::X, 1.0, &Lying { from, to });
    // North is on its left, going east.
    assert_eq!(east(-4.0, 4.0), Some(0.0));
    assert_eq!(east(-9.0, -2.0), Some(-3.5), "a road to its right");
    assert_eq!(east(-7.0, 0.5), Some(-1.0), "its wheels off the edge");
    assert_eq!(east(2.0, 9.0), Some(7.5), "the far side of one to its left");
    assert_eq!(east(-30.0, -20.0), None);
    let right = aside_m(DVec2::ZERO, DVec2::X, -1.0, &Lying { from: 2.0, to: 9.0 });
    assert_eq!(right, Some(-3.5), "one that keeps right");
    assert_eq!(
        aside_m(
            DVec2::ZERO,
            DVec2::Y,
            1.0,
            &Lying {
                from: -4.0,
                to: 4.0
            }
        ),
        None
    );
}

/// Blackfriars Bridge as it lay in 1900, at a small angle to today's street: a cab came through
/// its parapet.
#[test]
fn a_bus_follows_a_long_road_that_lies_at_an_angle_to_its_street() {
    /// Roads everywhere, but the one running east goes from 5 m south of its street to 5 m
    /// north of it.
    struct Askew;
    fn off_middle(at: DVec2) -> f64 {
        at.y + (at.x - 200.0) * 0.025
    }
    impl Roads for Askew {
        fn height_m(&self, at: DVec2, way: DVec2, _: Option<f64>) -> Option<f64> {
            let on = way.x < 0.8 || at.y < -100.0 || off_middle(at).abs() < 4.5;
            on.then_some(0.0)
        }
    }
    let square: [&[[f64; 2]]; 4] = [
        &[[0.0, 0.0], [400.0, 0.0]],
        &[[400.0, 0.0], [400.0, -300.0]],
        &[[400.0, -300.0], [0.0, -300.0]],
        &[[0.0, -300.0], [0.0, 0.0]],
    ];
    let streets: Vec<_> = (0..4u32)
        .map(|k| (k, (k + 1) % 4, false, square[k as usize]))
        .collect();
    let net = made_up(&streets);
    let basis = RegionFrame::at(51.5, 0.0).basis();
    let world = World {
        net: &net,
        basis: &basis,
        roads: &Askew,
    };
    let mut fleet = Fleet::new(7, TODAY, 2);
    let mut seen = 0;
    for _ in 0..(300.0 / DT) as usize {
        fleet.step(DT, DVec2::ZERO, &world);
        for at in fleet.buses.iter().map(|b| b.pose().at.truncate_height()) {
            if (30.0..370.0).contains(&at.x) && at.y > -30.0 {
                seen += 1;
                let off = off_middle(at);
                // All of it is on the road.
                assert!((-3.8..3.0).contains(&off), "{off} at {at}");
            }
        }
    }
    // One bus, some of the time: there is a street of 1.4 km.
    assert!(seen > 500, "{seen}");
}

#[test]
fn what_is_quick_waits_behind_a_slow_cart_and_never_drives_through_it() {
    use crate::transport::buses::carts::Cart;
    const MIX: Mix = &[
        (Kind::Cart(Cart::OxDray), 0.5),
        (Kind::Cart(Cart::Hansom), 0.5),
    ];
    let mut behind = 0.0_f64;
    let mut longest = 0.0_f64;
    drive_in((Town::London, MIX), &Unlit, [51.545, -0.1, 10.0], |fleet| {
        let mut waits = false;
        for a in &fleet.buses {
            for b in &fleet.buses {
                let (p, q) = (a.pose(), b.pose());
                if a.id == b.id || p.ahead.dot(q.ahead) < 0.9 {
                    continue;
                }
                assert!(!overlap(&p, &q), "{a:?} {b:?}");
                let quick = a.kind == Kind::Cart(Cart::Hansom) && b.kind != a.kind;
                let near = p.at.distance(q.at) < 14.0 && (q.at - p.at).dot(p.ahead) > 0.0;
                waits |= quick && near && a.speed() > 0.3 && a.speed() < 1.5;
            }
        }
        behind = if waits { behind + DT } else { 0.0 };
        longest = longest.max(behind);
    });
    // Longer than it would stand behind one that has broken down.
    assert!(longest > PATIENCE_S, "{longest}");
}
