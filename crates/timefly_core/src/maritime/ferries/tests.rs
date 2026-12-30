use super::*;
use crate::deep_time::YearsBp;
use bevy_math::DVec3;

/// The years of the game's stops that have ferries.
const YEARS: [i32; 7] = [1820, 1857, 1900, 1950, 1974, 1991, 2026];

/// The lines of a harbour in a year, whose boats have only each other to look out for.
struct Harbour {
    year: i32,
    spec: RegionSpec,
    lines: Vec<Line>,
}

struct Line {
    route: Route,
    hull: Hull,
    speed_mps: f64,
    round: Round,
}

fn local(spec: &RegionSpec, at: GeoDir) -> Option<DVec2> {
    let (x, z) = spec.frame().basis().dir_to_local(geo_to_render(at))?;
    Some(DVec2::new(x, z))
}

fn manhattan() -> GeoDir {
    latlon_to_geo(40.72, -73.98)
}

fn new_york() -> RegionSpec {
    RegionSpec::new(geo_to_render(manhattan()), YearsBp(0.0), 7)
}

fn line(spec: &RegionSpec, route: &Route, vessel: usize) -> Line {
    let v = &shipped_vessels()[vessel];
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

fn vessel(route: &Route, year: i32) -> Option<usize> {
    route.vessel(YearsBp::of_year(year))
}

fn lines(spec: &RegionSpec, year: i32) -> Vec<Line> {
    let routes = shipped_ferries().routes.iter().filter(|r| {
        let berth = shipped_ferries().berth(&r.calls[0]).unwrap();
        local(spec, berth.bow).is_some_and(|p| p.abs().max_element() < 60_000.0)
    });
    routes
        .filter_map(|r| Some(line(spec, r, vessel(r, year)?)))
        .collect()
}

/// Lines whose ways come this near each other (radians, 3 km) share a harbour.
const SHARED: f64 = 3_000.0 / 6_371_000.0;

/// Every harbour of `year`.
fn harbours(year: i32) -> Vec<Harbour> {
    let table = shipped_ferries();
    let mut groups: Vec<(Vec<&Route>, Vec<GeoDir>)> = Vec::new();
    for route in table.routes.iter().filter(|r| vessel(r, year).is_some()) {
        let berths = route.calls.iter().map(|c| table.berth(c).unwrap().bow);
        let mut group = (vec![route], berths.collect::<Vec<_>>());
        let near = |a: &[GeoDir], b: &[GeoDir]| {
            let mut pairs = a.iter().flat_map(|p| b.iter().map(move |q| (p, q)));
            pairs.any(|(p, q)| p.0.angle_between(q.0) < SHARED)
        };
        let (with, apart): (Vec<_>, Vec<_>) =
            groups.into_iter().partition(|g| near(&g.1, &group.1));
        for (routes, berths) in with {
            group.0.extend(routes);
            group.1.extend(berths);
        }
        groups = apart;
        groups.push(group);
    }
    let harbour = |(routes, berths): (Vec<&Route>, Vec<GeoDir>)| {
        let middle = berths.iter().map(|b| b.0).sum::<DVec3>().normalize();
        let spec = if berths
            .iter()
            .any(|b| b.0.angle_between(manhattan().0) < SHARED)
        {
            new_york()
        } else {
            RegionSpec::new(geo_to_render(GeoDir(middle)), YearsBp(0.0), 7)
        };
        let lines = routes.into_iter();
        let lines = lines.map(|r| line(&spec, r, vessel(r, year).unwrap()));
        let mut lines: Vec<Line> = lines.collect();
        let place = |l: &Line| table.routes.iter().position(|r| r.id == l.route.id);
        lines.sort_by_key(place);
        Harbour { year, spec, lines }
    };
    groups.into_iter().map(harbour).collect()
}

/// Runs `check` for every harbour of every year, each year's at once: it tells what is wrong.
fn each_harbour(check: impl Fn(&Harbour) -> Vec<String> + Sync) {
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let check = &check;
        let years = YEARS.map(|year| {
            scope.spawn(move || harbours(year).iter().flat_map(check).collect::<Vec<_>>())
        });
        years.into_iter().flat_map(|y| y.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Two boats keep at least this far (m) apart.
const APART_M: f64 = 3.0;

fn least_common_multiple(a: u32, b: u32) -> u32 {
    let (mut x, mut y) = (a, b);
    while y > 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
}

/// When (s) and where boats of `line`, begun `later` seconds on, first come too near those of
/// `other`; of a line and itself, two different boats.
fn meeting(line: &Line, later: f64, other: &Line) -> Option<(usize, DVec2)> {
    let itself = std::ptr::eq(line, other);
    let headways = [line, other].map(|l| l.route.headway_s);
    // After so long all of them are where they were.
    let again_s = least_common_multiple(headways[0], headways[1]) as usize;
    let boats = |l: &Line| 0..l.round.boats(l.route.headway_s());
    let at = |l: &Line, k: u32, t: f64| {
        let (s, _) = l.round.travel(k, l.route.headway_s(), t);
        l.round.pose(s, l.hull.length_m)
    };
    // They come together no faster than this (m/s).
    let closing = (line.speed_mps + other.speed_mps) * 1.05 + 1.0;
    let reach = (line.hull.length_m + other.hull.length_m) / 2.0 + APART_M;
    boats(line)
        .flat_map(|i| boats(other).map(move |j| (i, j)))
        .filter(|(i, j)| !itself || i < j)
        .filter_map(|(i, j)| {
            let mut t = 0;
            while t < again_s {
                let a = at(line, i, t as f64 + later);
                let b = at(other, j, t as f64);
                if a.meets(&line.hull, &b, &other.hull, APART_M) {
                    return Some((t, a.at_m));
                }
                let between = a.at_m.distance(b.at_m) - reach;
                t += (between / closing).max(1.0) as usize;
            }
            None
        })
        .min_by_key(|(t, _)| *t)
}

/// Every berth, landing and operator that a route names is there, and every landing is called at.
#[test]
fn routes_call_at_landings_there_are() {
    let table = shipped_ferries();
    for route in &table.routes {
        // A river cruise comes back to the quay it left.
        let cruise = |c: &Call| table.berth(c).is_some_and(|b| b.aside_m.is_some());
        let round_trip = route.calls.len() >= 2 || route.calls.iter().all(cruise);
        assert!(round_trip && 86_400 % route.headway_s == 0);
        assert!(f64::from(route.start_s) < route.headway_s(), "{}", route.id);
        assert!(YEARS.iter().any(|y| vessel(route, *y).is_some()));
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

/// Each date has its own lines, and none of another's.
#[test]
fn every_date_has_its_own_ferries() {
    let routes = |year: i32, network: &str| {
        let routes = shipped_ferries().routes.iter();
        routes
            .filter(|r| vessel(r, year).is_some() && r.network == network)
            .count()
    };
    let networks = ["east-river", "hudson", "narrows", "staten-island"];
    for (year, count) in [
        (1776, [0, 0, 0, 0]),
        (1820, [1, 1, 0, 0]),
        (1857, [12, 4, 0, 1]),
        (1900, [16, 12, 0, 1]),
        (1950, [0, 6, 1, 1]),
        (1974, [0, 0, 0, 1]),
        (1991, [0, 0, 0, 1]),
        (2026, [0, 0, 0, 1]),
    ] {
        assert_eq!(networks.map(|n| routes(year, n)), count, "{year}");
    }
    let elsewhere = [
        "baltimore-water-taxi",
        "locust-point-ferry",
        "toronto-island",
    ];
    let elsewhere = elsewhere.map(|n| YEARS.map(|y| routes(y, n) > 0));
    let (t, f) = (true, false);
    assert_eq!(elsewhere[0], [f, f, f, f, f, t, t]);
    assert_eq!(elsewhere[1], [f, t, t, f, f, f, f]);
    assert_eq!(elsewhere[2], [f, f, f, t, t, t, t]);
    let small = ["nyc-ferry", "ny-waterway"];
    assert_eq!(small.map(|n| routes(1991, n)), [0, 0]);
    assert_eq!(small.map(|n| routes(2026, n)), [5, 9]);
}

/// Boats glide: no jumps, no spins, no more than their speed; and each waits at every berth with
/// its bow to the landing.
#[test]
fn a_ferry_sails_smoothly_and_waits_at_each_landing() {
    each_harbour(sails_smoothly);
}

fn sails_smoothly(harbour: &Harbour) -> Vec<String> {
    let mut wrong = Vec::new();
    for line in &harbour.lines {
        let id = &line.route.id;
        wrong.extend(unsteady(line).map(|why| format!("{id}: {why}")));
        for call in &line.route.calls {
            let waits = waits_s(&harbour.spec, line, call);
            if waits < 45 {
                wrong.push(format!("{id}: {waits} s at {}", call.landing));
            }
        }
    }
    wrong
}

/// A boat of `line`'s pose and speed `t` seconds after its start.
fn sailing(line: &Line, t: f64) -> (Pose, f64) {
    let (s, speed) = line.round.travel(0, line.route.headway_s(), t);
    (line.round.pose(s, line.hull.length_m), speed)
}

/// What is wrong first with how a boat of `line` moves.
fn unsteady(line: &Line) -> Option<String> {
    let headway_s = line.route.headway_s();
    let boats = f64::from(line.round.boats(headway_s));
    if (line.round.lap_s - boats * headway_s).abs() > 1e-6 {
        return Some(format!("{} s round for {boats} boats", line.round.lap_s));
    }
    let (mut before, mut fastest) = (sailing(line, 0.0), 0.0_f64);
    for t in 1..=line.round.lap_s as usize {
        let now = sailing(line, t as f64);
        let far = before.0.at_m.distance(now.0.at_m);
        if far > line.speed_mps * 1.05 {
            return Some(format!("{far} m at {t} s"));
        }
        let turn = before.0.heading.angle_to(now.0.heading).abs();
        let most = Handling::of(&line.hull).turn_rad_s * 1.9;
        if turn > most {
            let at = now.0.at_m;
            return Some(format!("turns {turn}, not {most}, at {t} s, {at:.0}"));
        }
        let gain = (now.1 - before.1).abs();
        if gain > 1.0 {
            return Some(format!("{gain} m/s more at {t} s"));
        }
        fastest = fastest.max(now.1.abs());
        before = now;
    }
    let slow = fastest < 0.7 * line.speed_mps;
    slow.then(|| format!("no more than {fastest} m/s"))
}

/// How long (s) a boat of `line` lies at `call` with its bow to the landing.
fn waits_s(spec: &RegionSpec, line: &Line, call: &Call) -> usize {
    let berth = shipped_ferries().berth(call).unwrap();
    let to_local = |p| local(spec, p);
    let (bow, heading) = aligned(&to_local, berth.bow, berth.heading_deg).unwrap();
    let waits = |t: &usize| {
        let (pose, speed) = sailing(line, *t as f64);
        // Either end of a double-ender is its bow.
        let end = if line.route.double_ended {
            pose.heading * pose.heading.dot(heading).signum()
        } else {
            pose.heading
        };
        let there = pose.at_m + end * line.hull.length_m / 2.0;
        speed.abs() < 0.01 && there.distance(bow) < 0.5 && end.dot(heading) > 0.999
    };
    (0..line.round.lap_s as usize).filter(waits).count()
}

/// Whether `at` is inside a boat of `line` at `pose`, its bow drawn in if it has a pointed one.
fn aboard(pose: &Pose, line: &Line, at: DVec2) -> bool {
    // A bow may touch the fenders.
    let (length_m, beam_m) = (line.hull.length_m - 1.0, line.hull.beam_m);
    let off = at - pose.at_m;
    let (ahead, side) = (off.dot(pose.heading), off.dot(pose.heading.perp()).abs());
    let bow = length_m / 2.0 - ahead;
    let drawn_in_m = if line.route.double_ended {
        f64::INFINITY
    } else {
        1.5 + bow * 0.4
    };
    bow > 0.0 && ahead > -length_m / 2.0 && side < (beam_m / 2.0).min(drawn_in_m)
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

/// No ferry sails through a landing: its barges, its gangways, its piles, its slips or its house.
#[test]
fn ferries_keep_off_the_landings() {
    each_harbour(keep_off_the_landings);
}

fn keep_off_the_landings(harbour: &Harbour) -> Vec<String> {
    let mut wrong = Vec::new();
    let Harbour { spec, lines, .. } = harbour;
    let called = |l: &&Landing| {
        let mut calls = lines.iter().flat_map(|line| &line.route.calls);
        calls.any(|c| c.landing == l.id)
    };
    let to_local = |p| local(spec, p);
    let landings: Vec<(&str, DVec2, Vec<DVec2>)> = shipped_ferries()
        .landings
        .iter()
        .filter(called)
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
            let slips = l.berths.iter().flat_map(|b| {
                let (bow, heading) = aligned(&to_local, b.bow, b.heading_deg).unwrap();
                let racks = b.slip.map(|s| s.racks()).into_iter().flatten();
                let mut parts: Vec<DVec2> = racks
                    .flat_map(|r| [(r[0], r[1]), (r[1], r[2])])
                    .flat_map(|(a, z)| (0..=40).map(move |k| a.lerp(z, f64::from(k) / 40.0)))
                    .map(|p| bow - heading * p.x + heading.perp() * p.y)
                    .collect();
                if let Some(slip) = b.slip {
                    let middle = bow + heading * slip.bridge_m / 2.0;
                    parts.extend(over(middle, heading, [slip.bridge_m, slip.clear_m * 0.7]));
                }
                parts
            });
            let house = l.house.iter().flat_map(|h| {
                let (at, out) = aligned(&to_local, h.at, h.heading_deg).unwrap();
                over(at, out, [h.size_m[1], h.size_m[0]])
            });
            let all = barges.chain(gangways).chain(piles);
            let all = all.chain(slips).chain(house).collect();
            (&*l.id, to_local(l.berths[0].bow).unwrap(), all)
        })
        .collect();
    for line in lines {
        let near_m = 100.0 + line.hull.length_m;
        for t in 0..line.round.lap_s as usize {
            let (at, _) = line.round.travel(0, line.route.headway_s(), t as f64);
            let pose = line.round.pose(at, line.hull.length_m);
            for (id, middle, parts) in &landings {
                if middle.distance(pose.at_m) < near_m {
                    let hit = parts.iter().find(|p| aboard(&pose, line, **p));
                    if let Some(hit) = hit {
                        wrong.push(format!("{} hits {id} at {hit:.0}, {t} s", line.route.id));
                        break;
                    }
                }
            }
        }
    }
    wrong
}

/// No two ferries ever come near each other.
#[test]
fn ferries_never_meet() {
    each_harbour(|harbour| {
        let mut wrong = Vec::new();
        for (k, line) in harbour.lines.iter().enumerate() {
            let id = &line.route.id;
            for other in &harbour.lines[..=k] {
                if let Some((t, at)) = meeting(line, 0.0, other) {
                    let other = &other.route.id;
                    wrong.push(format!(
                        "{id} meets {other} at {at:.0}, {t} s: run rewrite_the_ferry_times"
                    ));
                }
            }
        }
        wrong
    });
}

/// Finds the `start_s` and `layover_s` of every route of a harbour: for each in turn, the evenest
/// layover and the first start that keep it clear of itself and of those before.
fn times(harbour: Harbour) -> Vec<Line> {
    let Harbour { year, spec, lines } = harbour;
    let mut order = lines;
    // The longest rounds first, which have the least choice.
    order.sort_by(|a, b| b.round.lap_s.total_cmp(&a.round.lap_s));
    let mut set: Vec<Line> = Vec::new();
    for Line { mut route, .. } in order {
        let headway_s = route.headway_s;
        route.start_s = 0;
        let mut layovers: Vec<u32> = (0..headway_s)
            .step_by((headway_s / 180).max(20) as usize)
            .collect();
        layovers.sort_by_key(|s| s.abs_diff(headway_s / 4));
        let mut trouble = std::collections::BTreeMap::<String, usize>::new();
        let mut note = |id: &str, at: DVec2| {
            *trouble
                .entry(format!("{id} near {}", (at / 50.0).round() * 50.0))
                .or_default() += 1;
        };
        let found = layovers.into_iter().find_map(|layover_s| {
            route.layover_s = layover_s;
            let mut line = line(&spec, &route, vessel(&route, year)?);
            if let Some((_, at)) = meeting(&line, 0.0, &line) {
                note("itself", at);
                return None;
            }
            let start_s = (0..headway_s)
                .step_by((headway_s / 360).max(10) as usize)
                .find(|&s| {
                    let mut hits = set
                        .iter()
                        .filter_map(|o| Some((meeting(&line, f64::from(s), o)?, o)));
                    match hits.next() {
                        Some(((_, at), other)) => note(&other.route.id, at),
                        None => return true,
                    }
                    false
                })?;
            line.route.start_s = start_s;
            line.round.offset_s = f64::from(start_s);
            Some(line)
        });
        let Some(line) = found else {
            println!("NO TIMES for {}: {trouble:#?}", route.id);
            continue;
        };
        let (id, boats) = (&line.route.id, line.round.boats(line.route.headway_s()));
        println!(
            "{id}: {boats} boats, start {}, layover {}",
            line.route.start_s, line.route.layover_s
        );
        set.push(line);
    }
    set
}

/// Rewrites the `start_s` and `layover_s` of the ferry tables after a change to their routes or to
/// how ferries sail. With `TIMEFLY_FERRIES`, only of the harbours with a route whose id starts so.
#[test]
#[ignore = "by hand: rewrites ferries.json, double_enders.json and world_ferries.json"]
fn rewrite_the_ferry_times() {
    let only = std::env::var("TIMEFLY_FERRIES").unwrap_or_default();
    let mut jobs: Vec<Harbour> = YEARS.into_iter().flat_map(harbours).collect();
    jobs.retain(|h| h.lines.iter().any(|l| l.route.id.starts_with(&only)));
    let jobs = std::sync::Mutex::new(jobs);
    let next = || jobs.lock().unwrap().pop();
    let work = || {
        let found = std::iter::from_fn(next).flat_map(times);
        found.collect::<Vec<Line>>()
    };
    let set: Vec<Line> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..4).map(|_| scope.spawn(work)).collect();
        let found = threads.into_iter().flat_map(|t| t.join().unwrap());
        found.collect()
    });
    for file in ["ferries.json", "double_enders.json", "world_ferries.json"] {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/culture");
        let path = std::path::Path::new(folder).join(file);
        let mut text = std::fs::read_to_string(&path).unwrap();
        for Line { route, .. } in &set {
            let Some(row) = text.find(&format!("\"id\": \"{}\", \"network\"", route.id)) else {
                continue;
            };
            for (key, value) in [("start_s", route.start_s), ("layover_s", route.layover_s)] {
                let key = format!("\"{key}\": ");
                let from = row + text[row..].find(&key).unwrap() + key.len();
                let to = from + text[from..].find(',').unwrap();
                text.replace_range(from..to, &value.to_string());
            }
        }
        std::fs::write(path, text).unwrap();
    }
}

/// Each ferry house keeps the ground it stands on, and only in the years its boats run.
#[test]
fn ferry_houses_keep_their_ground() {
    let grounds = |year| {
        let mut spec = new_york();
        spec.snapshot = YearsBp::of_year(year);
        house_grounds(&spec)
    };
    let slips = |year| -> Vec<DVec2> {
        let spec = new_york();
        let called = lines(&spec, year);
        let calls = called.iter().flat_map(|l| &l.route.calls);
        let berths = calls.filter_map(|c| shipped_ferries().berth(c));
        berths.filter_map(|b| local(&spec, b.bow)).collect()
    };
    for (year, houses) in [(1820, 4), (1776, 0), (2026, 0)] {
        assert_eq!(grounds(year).len(), houses, "{year}");
    }
    for year in [1820, 1857, 1900, 1950] {
        let slips = slips(year);
        for [at, out, half] in grounds(year) {
            let nearest = slips.iter().map(|s| *s - at);
            let bow = nearest
                .min_by(|a, b| a.length().total_cmp(&b.length()))
                .unwrap();
            assert!(
                bow.dot(out) > half.x,
                "{year}: a boat's bow stops off its front"
            );
            assert!(bow.length() < 40.0 + half.y, "{year}: {bow}");
        }
    }
}

/// A player who flies to New Orleans finds the Natchez on the river, most of the time: the game's
/// clock starts with her about to leave, and she lies at the wharf less than a quarter of it.
#[test]
fn the_natchez_leaves_soon_and_is_mostly_under_way() {
    let lines: Vec<Line> = harbours(2026).into_iter().flat_map(|h| h.lines).collect();
    let natchez = lines.iter().find(|l| l.route.id == "new-orleans-natchez");
    let natchez = natchez.expect("she sails at Present");
    let lap_s = natchez.round.lap_s as usize;
    let moves = |t: &usize| sailing(natchez, *t as f64).1.abs() > 0.05;
    let leaves_s = (0..lap_s).find(moves).unwrap();
    assert!((60..300).contains(&leaves_s), "leaves at {leaves_s} s");
    let under_way = (0..lap_s).filter(moves).count();
    assert!(4 * under_way > 3 * lap_s, "{under_way} of {lap_s} s");
}
