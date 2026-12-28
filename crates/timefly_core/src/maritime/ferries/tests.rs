use super::*;
use crate::deep_time::YearsBp;

/// The years of the game's stops that have ferries.
const YEARS: [i32; 7] = [1820, 1857, 1900, 1950, 1974, 1991, 2026];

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
    let routes = shipped_ferries().routes.iter();
    routes
        .filter_map(|r| Some(line(spec, r, vessel(r, year)?)))
        .collect()
}

/// Runs `check` for each year at once.
fn each_year(check: impl Fn(i32) + Sync) {
    std::thread::scope(|scope| {
        for year in YEARS {
            let check = &check;
            scope.spawn(move || check(year));
        }
    });
}

/// Two boats keep at least this far (m) apart.
const APART_M: f64 = 3.0;

/// Where the boats of `lines` are at each second of an hour, each with its line's index.
fn hour(lines: &[Line]) -> Vec<Vec<(usize, Pose)>> {
    let boats = |t: usize| {
        let of = |(k, line): (usize, &Line)| {
            let all: Vec<_> = line.boats(t as f64).map(|b| (k, b)).collect();
            all
        };
        lines.iter().enumerate().flat_map(of).collect()
    };
    (0..3600).map(boats).collect()
}

/// When (s) and where boats of `line`, begun `later` seconds on, first come too near one of `others`,
/// whose boats are where `hour` says.
fn meeting<'a>(
    line: &Line,
    later: f64,
    others: &'a [Line],
    hour: &[Vec<(usize, Pose)>],
) -> Option<(usize, DVec2, &'a Line)> {
    // Every route's boats are where they were an hour before.
    hour.iter().enumerate().find_map(|(t, theirs)| {
        line.boats(t as f64 + later).find_map(|a| {
            let hit = |(k, b): &&(usize, Pose)| a.meets(&line.hull, b, &others[*k].hull, APART_M);
            let (k, _) = theirs.iter().find(hit)?;
            Some((t, a.at_m, &others[*k]))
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
    let small = ["nyc-ferry", "ny-waterway"];
    assert_eq!(small.map(|n| routes(1991, n)), [0, 0]);
    assert_eq!(small.map(|n| routes(2026, n)), [5, 9]);
}

/// Boats glide: no jumps, no spins, no more than their speed; and each waits at every berth with
/// its bow to the landing.
#[test]
fn a_ferry_sails_smoothly_and_waits_at_each_landing() {
    each_year(|year| sails_smoothly(&new_york(), year));
}

fn sails_smoothly(spec: &RegionSpec, year: i32) {
    for line in lines(spec, year) {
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
            let most = Handling::of(&line.hull).turn_rad_s * 1.9;
            assert!(turn < most, "{id}: turns {turn} at {t} s");
            let gain = (now.1 - before.1).abs();
            assert!(gain < 1.0, "{id}: {gain} m/s more at {t} s");
            fastest = fastest.max(now.1.abs());
            before = now;
        }
        assert!(fastest > 0.7 * line.speed_mps, "{id}: {fastest} m/s");
        for call in &line.route.calls {
            let berth = shipped_ferries().berth(call).unwrap();
            let to_local = |p| local(spec, p);
            let (bow, heading) = aligned(&to_local, berth.bow, berth.heading_deg).unwrap();
            let waits = (0..line.round.lap_s as usize)
                .filter(|t| {
                    let (pose, speed) = at(*t as f64);
                    // Either end of a double-ender is its bow.
                    let end = if line.route.double_ended {
                        pose.heading * pose.heading.dot(heading).signum()
                    } else {
                        pose.heading
                    };
                    let there = pose.at_m + end * line.hull.length_m / 2.0;
                    speed.abs() < 0.01 && there.distance(bow) < 0.5 && end.dot(heading) > 0.999
                })
                .count();
            assert!(waits >= 45, "{id}: {waits} s at {}", call.landing);
        }
    }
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
    each_year(|year| keep_off_the_landings(&new_york(), year));
}

fn keep_off_the_landings(spec: &RegionSpec, year: i32) {
    let lines = lines(spec, year);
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
    for line in &lines {
        for t in 0..line.round.lap_s as usize {
            let (at, _) = line.round.travel(0, line.route.headway_s(), t as f64);
            let pose = line.round.pose(at, line.hull.length_m);
            for (id, middle, parts) in &landings {
                if middle.distance(pose.at_m) < 200.0 {
                    let hit = parts.iter().find(|p| aboard(&pose, line, **p));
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
    each_year(|year| never_meet(&lines(&new_york(), year)));
}

fn never_meet(lines: &[Line]) {
    for (k, line) in lines.iter().enumerate() {
        let id = &line.route.id;
        if let Some((t, at)) = meeting_itself(line) {
            panic!("{id} meets itself at {at}, {t} s: run rewrite_the_ferry_times");
        }
        if let Some((t, at, other)) = meeting(line, 0.0, &lines[..k], &hour(&lines[..k])) {
            let other = &other.route.id;
            panic!("{id} meets {other} at {at}, {t} s: run rewrite_the_ferry_times");
        }
    }
}

/// Finds the `start_s` and `layover_s` of every route of `year`: for each in turn, the evenest layover
/// and the first start that keep it clear of itself and of those before.
fn times(year: i32) -> Vec<Line> {
    let spec = new_york();
    let mut order = lines(&spec, year);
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
        let theirs = hour(&set);
        let found = layovers.into_iter().find_map(|layover_s| {
            route.layover_s = layover_s;
            let mut line = line(&spec, &route, vessel(&route, year)?);
            if let Some((_, at)) = meeting_itself(&line) {
                note("itself", at);
                return None;
            }
            let start_s = (0..headway_s as u32).step_by(10).find(|&s| {
                match meeting(&line, f64::from(s), &set, &theirs) {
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
    set
}

/// Rewrites the `start_s` and `layover_s` of `data/culture/ferries.json` and `double_enders.json`
/// after a change to their routes or to how ferries sail.
#[test]
#[ignore = "by hand: rewrites ferries.json and double_enders.json"]
fn rewrite_the_ferry_times() {
    let set: Vec<Line> = std::thread::scope(|scope| {
        let years = YEARS.map(|year| scope.spawn(move || times(year)));
        let found = years.into_iter().flat_map(|y| y.join().unwrap());
        found.collect()
    });
    for file in ["ferries.json", "double_enders.json"] {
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
