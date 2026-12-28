use super::*;
use crate::deep_time::YearsBp;
use crate::geo::geo_to_render;
use crate::maritime::{Vessel, Water, shipped_vessels};
use crate::region::grid::RegionSpec;

/// The vessel that sails `route`.
fn vessel(route: &Route) -> &'static Vessel {
    let sails =
        |v: &&Vessel| matches!(&v.water, Water::Ferries { network } if *network == route.network);
    shipped_vessels().iter().find(sails).expect("an operator")
}

struct Line {
    route: Route,
    hull: Hull,
    speed_mps: f64,
    round: Round,
}

impl Line {
    /// Its boats' poses `t` seconds after its start.
    fn boats(&self, t: f64) -> impl Iterator<Item = Pose> + '_ {
        let headway_s = self.route.headway_s();
        (0..self.round.boats(headway_s)).map(move |k| {
            let (at, _) = self.round.travel(k, headway_s, t);
            self.round.pose(at, self.hull.length_m)
        })
    }
}

fn local(spec: &RegionSpec, at: GeoDir) -> Option<DVec2> {
    let (x, z) = spec.frame().basis().dir_to_local(geo_to_render(at))?;
    Some(DVec2::new(x, z))
}

fn new_york() -> RegionSpec {
    let at = geo_to_render(latlon_to_geo(40.72, -73.98));
    RegionSpec::new(at, YearsBp(0.0), 7)
}

fn line(spec: &RegionSpec, route: &Route) -> Line {
    let v = vessel(route);
    let to_local = |at| local(spec, at);
    let mut unpaced = ();
    let table = shipped_ferries();
    let sailing = round(table, route, &v.hull, v.speed_mps, to_local, &mut unpaced);
    Line {
        route: route.clone(),
        hull: v.hull,
        speed_mps: v.speed_mps,
        round: futures_lite::future::block_on(sailing).expect("in the region"),
    }
}

fn lines(spec: &RegionSpec) -> Vec<Line> {
    let routes = shipped_ferries().routes.iter();
    routes.map(|r| line(spec, r)).collect()
}

/// Two boats keep at least this far (m) apart.
const APART_M: f64 = 3.0;

/// When (s) and where boats of `line`, begun `later` seconds on, first come too near one of `others`.
fn meeting<'a>(line: &Line, later: f64, others: &'a [Line]) -> Option<(usize, DVec2, &'a Line)> {
    // Every route's boats are where they were an hour before.
    (0..3600).find_map(|t| {
        let ours: Vec<Pose> = line.boats(t as f64 + later).collect();
        others.iter().find_map(|other| {
            other.boats(t as f64).find_map(|b| {
                let hit = ours
                    .iter()
                    .find(|a| a.meets(&line.hull, &b, &other.hull, APART_M))?;
                Some((t, hit.at_m, other))
            })
        })
    })
}

/// Every berth, landing and operator that a route names is there, and every landing is called at.
#[test]
fn routes_call_at_landings_there_are() {
    let table = shipped_ferries();
    for route in &table.routes {
        assert!(route.calls.len() >= 2 && 3600 % route.per_hour == 0);
        assert!(f64::from(route.start_s) < route.headway_s(), "{}", route.id);
        vessel(route);
        for call in &route.calls {
            assert!(table.berth(call).is_some(), "{}: {call:?}", route.id);
        }
    }
    for landing in &table.landings {
        let mut calls = table.routes.iter().flat_map(|r| &r.calls);
        assert!(calls.any(|c| c.landing == landing.id), "{}", landing.id);
    }
    let by = |network: &str| {
        let calls = table.routes.iter().filter(|r| r.network == network);
        let mut stops: Vec<_> = calls.flat_map(|r| &r.calls).map(|c| &c.landing).collect();
        stops.sort();
        stops.dedup();
        stops.len()
    };
    assert_eq!((by("nyc-ferry"), by("ny-waterway")), (25, 10));
}

/// Boats glide: no jumps, no spins, no more than their speed; and each waits at every berth with
/// its bow to the landing.
#[test]
fn a_ferry_sails_smoothly_and_waits_at_each_landing() {
    let spec = new_york();
    for line in lines(&spec) {
        let (id, headway_s) = (&line.route.id, line.route.headway_s());
        let at = |t: f64| {
            let (s, speed) = line.round.travel(0, headway_s, t);
            (line.round.pose(s, line.hull.length_m), speed)
        };
        let boats = f64::from(line.round.boats(headway_s));
        assert!((line.round.lap_s - boats * headway_s).abs() < 1e-6, "{id}");
        let (mut before, mut fastest) = (at(0.0), 0.0_f64);
        for t in 1..=line.round.lap_s as usize {
            let now = at(t as f64);
            let far = before.0.at_m.distance(now.0.at_m);
            let turn = before.0.heading.angle_to(now.0.heading).abs();
            assert!(far < line.speed_mps * 1.05, "{id}: {far} m at {t} s");
            assert!(turn < TURN_RAD_S * 1.9, "{id}: turns {turn} at {t} s");
            let gain = (now.1 - before.1).abs();
            assert!(gain < 1.0, "{id}: {gain} m/s more at {t} s");
            fastest = fastest.max(now.1);
            before = now;
        }
        assert!(fastest > 0.7 * line.speed_mps, "{id}: {fastest} m/s");
        for call in &line.route.calls {
            let berth = shipped_ferries().berth(call).unwrap();
            let to_local = |p| local(&spec, p);
            let (bow, heading) = aligned(&to_local, berth.bow, berth.heading_deg).unwrap();
            let waits = (0..line.round.lap_s as usize)
                .filter(|t| {
                    let (pose, speed) = at(*t as f64);
                    let there = pose.at_m + pose.heading * line.hull.length_m / 2.0;
                    speed.abs() < 0.01
                        && there.distance(bow) < 0.5
                        && pose.heading.dot(heading) > 0.999
                })
                .count();
            assert!(waits >= 45, "{id}: {waits} s at {}", call.landing);
        }
    }
}

/// Whether `at` is inside the hull of a boat of length and beam `size` at `pose`, its bow drawn in.
fn aboard(pose: &Pose, [length_m, beam_m]: [f64; 2], at: DVec2) -> bool {
    let off = at - pose.at_m;
    let (ahead, side) = (off.dot(pose.heading), off.dot(pose.heading.perp()).abs());
    let bow = length_m / 2.0 - ahead;
    bow > 0.0 && ahead > -length_m / 2.0 && side < (beam_m / 2.0).min(1.5 + bow * 0.4)
}

/// Points over a rectangle about a metre apart, its edges included.
fn over(middle: DVec2, along: DVec2, [length_m, width_m]: [f64; 2]) -> Vec<DVec2> {
    let (n, m) = (length_m.ceil() as i32, width_m.ceil() as i32);
    let at = |k: i32, n: i32, size: f64| (f64::from(k) / f64::from(n) - 0.5) * size;
    (0..=n)
        .flat_map(|i| (0..=m).map(move |j| (i, j)))
        .map(|(i, j)| middle + along * at(i, n, length_m) + along.perp() * at(j, m, width_m))
        .collect()
}

/// No ferry sails through a landing: its barges, its gangways or its piles.
#[test]
fn ferries_keep_off_the_landings() {
    let spec = new_york();
    let to_local = |p| local(&spec, p);
    let landings: Vec<(&str, DVec2, Vec<DVec2>)> = shipped_ferries()
        .landings
        .iter()
        .map(|l| {
            let barges = l.barges.iter().flat_map(|b| {
                let (at, along) = aligned(&to_local, b.at, b.heading_deg).unwrap();
                over(at, along, b.size_m)
            });
            let gangways = l.gangways.iter().flat_map(|g| {
                let (a, b) = (to_local(g.from).unwrap(), to_local(g.to).unwrap());
                over(
                    (a + b) / 2.0,
                    (b - a).normalize(),
                    [a.distance(b), g.width_m],
                )
            });
            let piles = l.piles.iter().map(|p| to_local(*p).unwrap());
            let all = barges.chain(gangways).chain(piles).collect();
            (&*l.id, to_local(l.berths[0].bow).unwrap(), all)
        })
        .collect();
    for line in lines(&spec) {
        // A bow may touch the fenders.
        let size = [line.hull.length_m - 1.0, line.hull.beam_m];
        for t in 0..line.round.lap_s as usize {
            let (at, _) = line.round.travel(0, line.route.headway_s(), t as f64);
            let pose = line.round.pose(at, line.hull.length_m);
            for (id, middle, parts) in &landings {
                if middle.distance(pose.at_m) < 200.0 {
                    let hit = parts.iter().find(|p| aboard(&pose, size, **p));
                    assert!(
                        hit.is_none(),
                        "{} hits {id} at {hit:?}, {t} s",
                        line.route.id
                    );
                }
            }
        }
    }
}

/// When (s) and where two boats of `line` first come too near each other.
fn meeting_itself(line: &Line) -> Option<(usize, DVec2)> {
    (0..line.route.headway_s() as usize).find_map(|t| {
        let boats: Vec<Pose> = line.boats(t as f64).collect();
        boats.iter().enumerate().find_map(|(i, a)| {
            let hit = |b: &Pose| a.meets(&line.hull, b, &line.hull, APART_M);
            boats[..i].iter().any(hit).then_some((t, a.at_m))
        })
    })
}

/// No two ferries ever come near each other.
#[test]
fn ferries_never_meet() {
    let lines = lines(&new_york());
    for (k, line) in lines.iter().enumerate() {
        let id = &line.route.id;
        if let Some((t, at)) = meeting_itself(line) {
            panic!("{id} meets itself at {at}, {t} s: run rewrite_the_ferry_times");
        }
        if let Some((t, at, other)) = meeting(line, 0.0, &lines[..k]) {
            let other = &other.route.id;
            panic!("{id} meets {other} at {at}, {t} s: run rewrite_the_ferry_times");
        }
    }
}

/// Rewrites the `start_s` and `layover_s` of `data/culture/ferries.json` after a change to its
/// routes or to how ferries sail: for each route in turn, the evenest layover and the first start
/// that keep it clear of itself and of those before.
#[test]
#[ignore = "by hand: rewrites ferries.json"]
fn rewrite_the_ferry_times() {
    let spec = new_york();
    let mut order = lines(&spec);
    // The longest rounds first, which have the least choice.
    order.sort_by(|a, b| b.round.lap_s.total_cmp(&a.round.lap_s));
    let mut set: Vec<Line> = Vec::new();
    for Line { mut route, .. } in order {
        let headway_s = route.headway_s();
        route.start_s = 0;
        let mut layovers: Vec<u32> = (0..headway_s as u32).step_by(20).collect();
        layovers.sort_by_key(|s| s.abs_diff(headway_s as u32 / 4));
        let mut trouble = std::collections::BTreeMap::<String, usize>::new();
        let mut note = |id: &str, at: DVec2| {
            *trouble
                .entry(format!("{id} near {}", (at / 50.0).round() * 50.0))
                .or_default() += 1;
        };
        let found = layovers.into_iter().find_map(|layover_s| {
            route.layover_s = layover_s;
            let mut line = line(&spec, &route);
            if let Some((_, at)) = meeting_itself(&line) {
                note("itself", at);
                return None;
            }
            let start_s = (0..headway_s as u32).step_by(10).find(|&s| {
                match meeting(&line, f64::from(s), &set) {
                    Some((_, at, other)) => note(&other.route.id, at),
                    None => return true,
                }
                false
            })?;
            line.route.start_s = start_s;
            line.round.offset_s = f64::from(start_s);
            Some(line)
        });
        let Some(line) = found else {
            panic!("no times for {}: {trouble:#?}", route.id);
        };
        let (id, boats) = (&line.route.id, line.round.boats(headway_s));
        println!(
            "{id}: {boats} boats, start {}, layover {}",
            line.route.start_s, line.route.layover_s
        );
        set.push(line);
    }
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/culture/ferries.json"
    );
    let mut text = std::fs::read_to_string(path).unwrap();
    for Line { route, .. } in set {
        let row = text
            .find(&format!("\"id\": \"{}\", \"network\"", route.id))
            .unwrap();
        for (key, value) in [("start_s", route.start_s), ("layover_s", route.layover_s)] {
            let key = format!("\"{key}\": ");
            let from = row + text[row..].find(&key).unwrap() + key.len();
            let to = from + text[from..].find(',').unwrap();
            text.replace_range(from..to, &value.to_string());
        }
    }
    std::fs::write(path, text).unwrap();
}
