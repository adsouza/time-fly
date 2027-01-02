use super::*;
use bevy_math::IVec2;
use std::collections::HashSet;
use std::sync::LazyLock;
use timefly_core::flight::underground::Cavity;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::frame::RegionFrame;
use timefly_core::transport::subway::{Opening, stations};

/// A street that climbs a little to the north, and rolls.
fn ground(p: DVec2) -> f64 {
    12.0 - p.y * 0.002 + (p.x / 90.0).sin() * 0.4
}

const NOW: Era = Era {
    year: CalendarYear::PRESENT,
};

/// Every station on that ground.
pub(super) static PLANS: LazyLock<Vec<(&'static Station, Plan)>> = LazyLock::new(|| {
    let basis = |lat, lon| {
        let center = geo_to_render(latlon_to_geo(lat, lon));
        RegionFrame { center }.basis()
    };
    let all = City::ALL.map(|city| {
        let [lat, lon] = city.middle();
        (city, basis(lat, lon))
    });
    let site = |s: &Station| {
        let own = all.iter().find(|(city, _)| *city == s.division.city());
        s.site(&own.expect("its city").1)
    };
    stations()
        .iter()
        .map(|s| (s, Plan::new(s, &site(s).unwrap(), NOW, ground)))
        .collect()
});

/// Walks a fly of the game's size from `from` to `to`, floored and stopped as in the game.
/// How far it got from `to`.
fn walk(cavity: &Cavity, obstacles: &[Obstacle], from: DVec3, path: &[DVec3]) -> (DVec3, f64) {
    const RADIUS_M: f64 = 0.1;
    const STEP_M: f64 = 0.1;
    let mut p = from;
    let mut left = 0.0;
    for &to in path {
        for _ in 0..((p.distance(to) / STEP_M) as usize * 2 + 20) {
            let d = to - p;
            if d.length() < 0.15 {
                break;
            }
            let before = p;
            p += d.normalize() * STEP_M.min(d.length());
            for _ in 0..4 {
                let mut met = false;
                for o in obstacles {
                    if let Some(push) = o.contact(p, RADIUS_M) {
                        p += push.normal * push.depth_m;
                        met = true;
                    }
                }
                if !met {
                    break;
                }
            }
            let floor = cavity.floor_from(before, |x, z| ground(DVec2::new(x, z)));
            p.y = p.y.max(floor(p.x, p.z) + RADIUS_M);
        }
        left = p.distance(to);
        if left > 0.5 {
            break;
        }
    }
    (p, left)
}

fn near(obstacles: &[Obstacle], p: DVec3, reach: f64) -> Vec<Obstacle> {
    obstacles
        .iter()
        .filter(|o| o.ground_distance_m(p.xz()) < reach)
        .copied()
        .collect()
}

#[test]
fn cutting_a_square_out_of_a_square_leaves_the_rest() {
    let square = |r: f32| [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| Vec2::new(x, y));
    let pieces = cut_out(square(2.0).to_vec(), &square(1.0));
    let left: f32 = pieces.iter().map(|p| area(p)).sum();
    assert!((left - 12.0).abs() < 1e-4, "{left}");
    assert!(pieces.iter().all(|p| area(p) > 0.0));
    // A hole beside it takes nothing away.
    let off = square(1.0).map(|p| p + Vec2::X * 9.0);
    let whole: f32 = cut_out(square(2.0).to_vec(), &off)
        .iter()
        .map(|p| area(p))
        .sum();
    assert!((whole - 16.0).abs() < 1e-4);
}

#[test]
fn a_fly_gets_from_every_sidewalk_down_to_the_station() {
    let mut stuck = Vec::new();
    let mut tried = 0;
    for (station, plan) in PLANS.iter() {
        let cavity = Cavity(plan.rooms());
        let obstacles = plan.obstacles();
        for run in plan.runs.iter().filter(|r| r.street.is_some()) {
            tried += 1;
            let at = |u: f32, up: f32| plan.origin + run.at(u, 0.0, run.floor(u) + up).as_dvec3();
            let start = at(-1.5, 0.6);
            let path = [
                at(-0.2, 0.5),
                at(run.length, 0.6),
                at(run.length + 0.4, 0.8),
            ];
            let close = near(&obstacles, start, 40.0);
            let (end, left) = walk(&cavity, &close, start, &path);
            if left > 0.5 {
                stuck.push(format!(
                    "{} {} stops {left:.1} m short at {:.1} under the street",
                    station.name,
                    station.stop,
                    start.y - end.y
                ));
            }
            // And over its railings from above, unless there is a roof.
            let above = at(3.0, 6.5);
            let (_, left) = walk(&cavity, &close, above, &[at(3.0, 0.3)]);
            if (left > 0.5) != run.roofed {
                stuck.push(format!(
                    "{} {} from above {left:.1}",
                    station.name, station.stop
                ));
            }
        }
    }
    assert!(tried > 1_100);
    assert!(
        stuck.is_empty(),
        "{} of {tried}: {:#?}",
        stuck.len(),
        &stuck[..stuck.len().min(12)]
    );
}

#[test]
fn every_stair_inside_leads_to_a_platform() {
    let mut stuck = Vec::new();
    for (station, plan) in PLANS.iter() {
        let cavity = Cavity(plan.rooms());
        let obstacles = plan.obstacles();
        for run in plan.runs.iter().filter(|r| r.street.is_none()) {
            let at = |u: f32, up: f32| plan.origin + run.at(u, 0.0, run.floor(u) + up).as_dvec3();
            let start = at(-0.6, 0.8);
            let path = [at(run.length / 2.0, 0.8), at(run.length + 1.0, 0.8)];
            let close = near(&obstacles, start, f64::from(run.length) + 4.0);
            let (end, left) = walk(&cavity, &close, start, &path);
            let on_platform = plan
                .halls
                .iter()
                .any(|h| (plan.origin.y + f64::from(h.floor) - end.y).abs() < 1.2);
            if left > 0.5 || !on_platform {
                stuck.push(format!(
                    "{} {} {left:.1} short, {:.1} down of {:.1}",
                    station.name,
                    station.stop,
                    start.y - end.y,
                    run.drop
                ));
            }
        }
    }
    assert!(
        stuck.is_empty(),
        "{}: {:#?}",
        stuck.len(),
        &stuck[..stuck.len().min(12)]
    );
}

#[test]
fn nothing_under_the_street_reaches_up_through_it() {
    for (station, plan) in PLANS.iter() {
        for space in &plan.spaces {
            let top = plan.origin.y + f64::from(space.floor + space.height);
            if matches!(space.kind, Use::Tunnel) {
                continue;
            }
            for c in space.corners {
                let over = ground(plan.world(c, 0.0).xz()) - top;
                assert!(
                    over > 0.4,
                    "{} {}: {over:.2} m of cover",
                    station.name,
                    station.stop
                );
            }
        }
    }
}

#[test]
fn a_dive_into_the_street_beside_a_stair_stays_on_it() {
    let (_, plan) = &PLANS[0];
    let cavity = Cavity(plan.rooms());
    let run = plan.runs.iter().find(|r| r.street.is_some()).unwrap();
    let beside = plan.origin + run.at(3.0, 4.0, run.top.y + 1.0).as_dvec3();
    let floor = cavity.floor_from(beside, |x, z| ground(DVec2::new(x, z)));
    assert_eq!(floor(beside.x, beside.z), ground(beside.xz()));
}

#[test]
fn a_station_has_its_walls_and_its_name() {
    for stop in ["634", "A32", "631", "127", "R20"] {
        let (station, plan) = PLANS.iter().find(|(s, _)| s.stop == stop).unwrap();
        for year in [1929, 1950, 2026] {
            let era = Era {
                year: CalendarYear(year),
            };
            let inside = interior(plan, station, era);
            let count = |m: &bevy_mesh::Mesh| m.count_vertices();
            assert!(count(&inside.tiled) > 500, "{}", station.name);
            // Times Square is four stations.
            let most = if stop == "127" { 320_000 } else { 265_000 };
            assert!(
                count(&inside.plain) < most,
                "{} {}",
                station.name,
                count(&inside.plain)
            );
            assert!(count(&inside.glow) > 100);
            let out = street(plan, station, era, Vec3::Y);
            assert!(count(&out.iron) > 1_000 && count(&out.globes) > 0);
        }
        assert!(plan.walls.len() > 8);
    }
}

#[test]
fn interior_and_mouths_cover_paris_and_asian_divisions() {
    use timefly_core::transport::subway::Division;
    let era = Era {
        year: CalendarYear(2026),
    };
    let pa12 = PLANS
        .iter()
        .find(|(s, _)| {
            s.division == Division::Paris && s.routes.iter().any(|r| r.starts_with("PA12"))
        })
        .expect("Paris line 12 station");
    let pa_other = PLANS
        .iter()
        .find(|(s, _)| {
            s.division == Division::Paris && !s.routes.iter().any(|r| r.starts_with("PA12"))
        })
        .expect("Paris non-line-12 station");
    let nyc = PLANS.iter().find(|(s, _)| s.stop == "634").unwrap();
    for hall in &nyc.1.halls {
        assert!(!hall.vaulted || !hall.mouths().is_empty());
        if !hall.vaulted {
            assert!(hall.mouths().is_empty());
        }
    }
    for (station, plan) in [pa12, pa_other] {
        let inside = interior(plan, station, era);
        assert!(inside.tiled.count_vertices() > 100, "{}", station.name);
        let vaulted = plan.halls.iter().find(|h| h.vaulted).expect("vaulted hall");
        let mouths = vaulted.mouths();
        assert!(!mouths.is_empty(), "{}", station.name);
        for piece in mouths {
            for (p, _) in piece.corners {
                assert!(p.y <= vaulted.ceiling(p.xz()) + 1e-4);
            }
        }
    }
    for div in [Division::Beijing, Division::Shanghai, Division::Seoul] {
        let (station, plan) = PLANS
            .iter()
            .find(|(s, _)| s.division == div)
            .unwrap_or_else(|| panic!("station for {div:?}"));
        let inside = interior(plan, station, era);
        assert!(inside.tiled.count_vertices() > 100, "{}", station.name);
    }
}

#[test]
fn openings_and_stairs_agree() {
    let (_, plan) = &PLANS[0];
    for run in plan.runs.iter().filter(|r| r.street.is_some()) {
        let o = Opening {
            top: DVec2::ZERO,
            along: DVec2::X,
        };
        assert_eq!(o.corners(0.0, 0.0)[1].x as f32, run.open);
    }
}

/// The first City Hall station in `year`.
pub(super) fn city_hall_in(year: i32) -> (&'static Station, Plan) {
    let center = geo_to_render(latlon_to_geo(40.7, -74.0));
    let basis = RegionFrame { center }.basis();
    let station = stations()
        .iter()
        .find(|s| s.design == Design::CityHall)
        .unwrap();
    let era = Era {
        year: CalendarYear(year),
    };
    let site = station.site(&basis).unwrap();
    (station, Plan::new(station, &site, era, ground))
}

#[test]
fn a_fly_gets_from_the_park_to_city_halls_track() {
    for (year, ways) in [(1929, 2), (1950, 1), (2026, 1)] {
        let (_, plan) = city_hall_in(year);
        let cavity = Cavity(plan.rooms());
        let obstacles = plan.obstacles();
        let street: Vec<_> = plan.runs.iter().filter(|r| r.street.is_some()).collect();
        assert_eq!(street.len(), ways);
        let down = plan.runs.iter().find(|r| r.vaulted).unwrap();
        let room = plan.spaces.iter().find(|s| s.kind == Use::Chamber).unwrap();
        let tickets = mean(&room.corners);
        let world = |p: Vec2, y: f32| plan.world(p, y);
        for run in street {
            let along = |r: &Run, u: f32| world(r.at(u, 0.0, 0.0).xz(), r.floor(u) + 0.8);
            let landing = run.at(run.length + 1.2, 0.0, 0.0).xz();
            // Through the passage in the middle of the ticket hall's side.
            let across = down.along.perp();
            let side = across * across.dot(landing - tickets).signum();
            let path = [
                along(run, 0.0),
                along(run, run.length),
                world(tickets + side * 6.4, room.floor + 0.8),
                world(tickets, room.floor + 0.8),
                along(down, 0.0),
                along(down, down.length),
                along(down, down.length + 5.5),
            ];
            let (end, left) = walk(&cavity, &obstacles, along(run, -1.5), &path);
            assert!(left < 0.5, "{year}: {left:.1} m short at {end}");
        }
    }
}

#[test]
fn nothing_gets_out_through_city_halls_vaults() {
    let (_, plan) = city_hall_in(1929);
    let cavity = Cavity(plan.rooms());
    let obstacles = plan.obstacles();
    let hall = &plan.halls[0];
    let crown = hall.floor + 5.65;
    for i in 0..hall.walls[0].len() - 1 {
        let mid = |w: &[Vec2]| (w[i] + w[i + 1]) / 2.0;
        let (inner, outer) = (mid(&hall.walls[0]), mid(&hall.walls[1]));
        let from = plan.world(inner.lerp(outer, 0.5), hall.floor + 2.5);
        for f in [0.12, 0.3, 0.5, 0.7, 0.88] {
            let to = plan.world(inner.lerp(outer, f), hall.floor + 9.0);
            let close = near(&obstacles, from, 12.0);
            let (end, _) = walk(&cavity, &close, from, &[to]);
            let over = end.y - plan.origin.y;
            assert!(over < f64::from(crown), "vault {i} at {f}: {over:.2}");
        }
    }
}

#[test]
fn city_hall_is_fitted_out_for_its_years() {
    let count = |m: &bevy_mesh::Mesh| m.count_vertices();
    let built = [1929, 1974, 2026].map(|year| {
        let (station, plan) = city_hall_in(year);
        let inside = interior(&plan, station, plan.era);
        assert!(count(inside.woven.as_ref().expect("vaults")) > 5_000);
        assert!(count(&inside.plain) < 260_000, "{}", count(&inside.plain));
        let out = street(&plan, station, plan.era, Vec3::Y);
        (count(&inside.plain), count(&out.globes))
    });
    // The plaques were away in the 1970s, and the lamps over the stairs went with the roofs.
    assert!(built[1].0 < built[2].0 && built[2].0 < built[0].0);
    assert!(built[0].1 > 0 && built[2].1 == 0);
}

fn by_hand(design: Design) -> &'static (&'static Station, Plan) {
    PLANS.iter().find(|(s, _)| s.design == design).unwrap()
}

fn within(p: Vec2, space: &Space) -> bool {
    inside(p, p + Vec2::splat(1e-3), &space.corners).is_some()
}

/// Which of `ends` can be flown to from each other over the floor of the concourses, as a number
/// for each lot of them.
fn joined_up(plan: &Plan, ends: &[Vec2]) -> Vec<usize> {
    const CELL_M: f32 = 0.4;
    // Over the turnstiles.
    let eye = plan.spaces_floor() + 1.7;
    let obstacles = plan.obstacles();
    let cell = |p: Vec2| (p / CELL_M).round().as_ivec2();
    let free = |c: IVec2| {
        let p = c.as_vec2() * CELL_M;
        let mut rooms = plan.spaces.iter();
        rooms.any(|s| matches!(s.kind, Use::TicketHall | Use::Passage) && within(p, s))
            && !obstacles
                .iter()
                .any(|o| o.contact(plan.world(p, eye), 0.15).is_some())
    };
    let mut lots: Vec<HashSet<IVec2>> = Vec::new();
    let mut found = Vec::new();
    for end in ends.iter().map(|&p| cell(p)) {
        let known = lots.iter().position(|lot| lot.contains(&end));
        found.push(known.unwrap_or(lots.len()));
        if known.is_some() {
            continue;
        }
        let mut seen = HashSet::from([end]);
        let mut next = vec![end];
        while let Some(c) = next.pop() {
            for n in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y].map(|d| c + d) {
                if !seen.contains(&n) && free(n) {
                    seen.insert(n);
                    next.push(n);
                }
            }
        }
        lots.push(seen);
    }
    found
}

/// From any stair of a joined station one gets to every line's platforms, and to every other
/// stair: through the concourses, between their piers, or along a platform to the next concourse.
#[test]
fn the_great_stations_are_joined_under_the_street() {
    for (design, lines) in [(Design::GrandCentral, 3), (Design::TimesSquare, 4)] {
        let (station, plan) = by_hand(design);
        assert_eq!(plan.halls.len(), lines);
        assert!(plan.piers.len() > 12, "{}", plan.piers.len());
        let heads: Vec<Vec2> = plan
            .runs
            .iter()
            .map(|r| {
                let u = match r.street {
                    Some(_) => r.length + 0.8,
                    None => -0.8,
                };
                r.at(u, 0.0, 0.0).xz()
            })
            .collect();
        let mut lots = joined_up(plan, &heads);
        // The concourses with stairs to the same platforms are one.
        for index in 0..lines {
            let to: Vec<usize> = (0..lots.len())
                .filter(|&i| {
                    let run = &plan.runs[i];
                    let foot = run.at(run.length + 0.5, 0.0, 0.0).xz();
                    let lands = |s: &Space| s.kind == Use::Hall(index) && within(foot, s);
                    run.street.is_none()
                        && (run.floor(run.length) - plan.halls[index].floor).abs() < 0.3
                        && plan.spaces.iter().any(lands)
                })
                .map(|i| lots[i])
                .collect();
            let first = *to.first().expect("a stair to every line");
            for lot in &mut lots {
                if to.contains(lot) {
                    *lot = first;
                }
            }
        }
        let apart: Vec<_> = lots
            .iter()
            .zip(&heads)
            .filter(|(l, _)| **l != lots[0])
            .collect();
        assert!(apart.is_empty(), "{}: {apart:?}", station.name);
    }
}

#[test]
fn the_art_at_times_square_came_in_its_years() {
    let (_, plan) = by_hand(Design::TimesSquare);
    let hung = |year: i32| {
        let era = Era {
            year: CalendarYear(year),
        };
        [joined::mural_wall(plan, era), joined::revel_wall(plan, era)].map(|w| w.is_some())
    };
    assert_eq!(hung(1991), [false, false]);
    assert_eq!(hung(2026), [true, true]);
}

/// Tony, 2026-12-28: "Can we add countdown clock displays to show imminent train arrivals on
/// platforms in the present?"
#[test]
fn the_platforms_have_clocks_today() {
    let (mut clocks, mut without) = (0, 0);
    for (station, plan) in PLANS.iter().filter(|(s, _)| s.design != Design::CityHall) {
        let all = plan.clocks();
        let platforms: usize = station.halls.iter().map(|h| h.platforms.len()).sum();
        clocks += all.len();
        without += platforms - all.len();
        for platform in &all {
            let hall = &station.halls[platform.platform[0]];
            let floor = -hall.depth as f32;
            assert!(platform.lowest() > floor + 2.1, "{}", station.name);
        }
    }
    println!("{clocks} platforms with clocks, {without} without");
    assert!(without * 20 < clocks);
    let basis = RegionFrame::at(40.7, -74.0).basis();
    let (station, _) = PLANS[0];
    let then = Era {
        year: CalendarYear(1991),
    };
    let plan = Plan::new(station, &station.site(&basis).unwrap(), then, ground);
    assert!(plan.clocks().is_empty());
}

#[test]
fn a_sign_hangs_clear_over_every_way_down() {
    for (station, plan) in PLANS.iter() {
        let open = station.stairs.iter().filter(|s| s.is_open(NOW.year));
        let ways: Vec<_> = plan.entrances().collect();
        assert_eq!(ways.len(), open.count(), "{}", station.name);
        let obstacles = plan.obstacles();
        let rooms = Cavity(plan.rooms());
        for way in ways {
            assert!(rooms.contains(way.top), "{}", station.name);
            let up = way.over.y - way.top.y;
            assert!((2.5..5.0).contains(&up), "{}: {up} m", station.name);
            let met = near(&obstacles, way.over, 3.0);
            assert!(met.iter().all(|o| o.contact(way.over, 0.1).is_none()));
        }
    }
}

#[test]
fn a_sign_shows_near_by_and_goes_at_the_top_step() {
    let way = PLANS[0].1.entrances().next().unwrap();
    let shows = |off: DVec3| way.beckons(way.top + off);
    assert_eq!(shows(DVec3::X * 260.0), 0.0);
    assert!((0.1..0.9).contains(&shows(DVec3::X * 215.0)));
    assert_eq!(shows(DVec3::new(60.0, 40.0, 0.0)), 1.0);
    assert_eq!(shows(DVec3::Y * 3.0), 0.0);
}

#[test]
fn platform_waiters_sit_on_benches_across_cities_and_eras() {
    use timefly_people::HEAD_M;
    let (_, ch_plan) = city_hall_in(1929);
    let ch_station = stations()
        .iter()
        .find(|s| s.design == Design::CityHall)
        .unwrap();
    assert!(interior(&ch_plan, ch_station, ch_plan.era).people.is_none());

    for city in City::ALL {
        let mut city_people = 0usize;
        let mut checked = 0usize;
        for (station, plan) in PLANS
            .iter()
            .filter(|(s, _)| s.division.city() == city && s.design != Design::CityHall)
            .take(12)
        {
            let posts: Vec<Vec2> = plan
                .halls
                .iter()
                .flat_map(BuiltHall::columns)
                .chain(plan.piers.iter().map(|p| p.at))
                .collect();
            for year in [1929, 1974, 2026] {
                let era = Era {
                    year: CalendarYear(year),
                };
                let inside = interior(plan, station, era);
                let Some(people) = inside.people else {
                    continue;
                };
                checked += 1;
                city_people += people.heads.len() + people.movers.len();
                if !people.heads.is_empty() {
                    assert!(people.bodies.count_vertices() > 0);
                }
                assert!(!people.slots.is_empty());
                for head in &people.heads {
                    let at = Vec2::new(head.neck.x, head.neck.z);
                    let hall = plan
                        .halls
                        .iter()
                        .find(|h| head.neck.y > h.floor + 0.5 && head.neck.y < h.floor + h.height)
                        .unwrap_or_else(|| {
                            panic!("{} {year}: head y {}", station.name, head.neck.y)
                        });
                    assert!(head.neck.y + HEAD_M < hall.ceiling(at) + 0.05);
                    assert!(
                        !plan.in_a_stair(at, hall.floor, hall.floor + 2.0),
                        "{} {year}: head in stair at {at}",
                        station.name
                    );
                    assert!(
                        posts.iter().all(|c| c.distance(at) >= 0.78),
                        "{} {year}: head near post at {at}",
                        station.name
                    );
                }
                for mover in &people.movers {
                    let slot = people.slots[mover.slot];
                    let at = Vec2::new(slot.origin.x, slot.origin.z);
                    assert!(
                        !plan.in_a_stair(at, slot.origin.y, slot.origin.y + 2.0),
                        "{} {year}: mover in stair at {at}",
                        station.name
                    );
                    assert!(
                        posts.iter().all(|c| c.distance(at) >= 0.78),
                        "{} {year}: mover near post at {at}",
                        station.name
                    );
                }
            }
        }
        assert!(
            checked > 0 && city_people > 0,
            "{city:?}: {checked} {city_people}"
        );
    }

    // Verify side-platform sitters face their track (away from the back wall).
    let mut side_checked = 0usize;
    for (station, plan) in PLANS.iter().filter(|(s, _)| s.design != Design::CityHall) {
        let side_halls: Vec<_> = plan
            .halls
            .iter()
            .filter(|h| h.platforms.len() == 2 && h.on_platform == [true, true])
            .collect();
        if side_halls.is_empty() {
            continue;
        }
        let inside = interior(plan, station, NOW);
        let Some(people) = inside.people else {
            continue;
        };
        for hall in side_halls {
            for (pi, [left, right]) in hall.platforms.iter().enumerate() {
                let wall = if pi == 0 { left } else { right };
                let track = if pi == 0 { right } else { left };
                let (mid_w, mid_t) = (
                    (wall[0] + wall[wall.len() - 1]) * 0.5,
                    (track[0] + track[track.len() - 1]) * 0.5,
                );
                let out = (mid_t - mid_w).normalize_or_zero();
                let mid = (mid_w + mid_t) * 0.5;
                let half_len = wall[0].distance(wall[wall.len() - 1]) * 0.5;
                let along = (wall[wall.len() - 1] - wall[0]).normalize_or_zero();
                for head in &people.heads {
                    let at = Vec2::new(head.neck.x, head.neck.z);
                    let d = at - mid;
                    if (head.neck.y - hall.floor).abs() < 2.2
                        && d.dot(along).abs() < half_len
                        && d.dot(out).abs() < mid_w.distance(mid_t) * 0.5
                    {
                        let look = bevy_math::Quat::from_rotation_y(head.yaw) * Vec3::X;
                        let dot = Vec2::new(look.x, look.z).dot(out);
                        assert!(dot > 0.7, "{} facing dot {dot}", station.name);
                        side_checked += 1;
                    }
                }
                for mover in &people.movers {
                    let slot = people.slots[mover.slot];
                    let at = Vec2::new(slot.origin.x, slot.origin.z);
                    let d = at - mid;
                    if (slot.origin.y - hall.floor).abs() < 0.5
                        && d.dot(along).abs() < half_len
                        && d.dot(out).abs() < mid_w.distance(mid_t) * 0.5
                    {
                        assert!(
                            slot.face.dot(out) > 0.7,
                            "{} mover facing dot {}",
                            station.name,
                            slot.face.dot(out)
                        );
                        side_checked += 1;
                    }
                }
            }
        }
        if side_checked >= 20 {
            break;
        }
    }
    assert!(side_checked >= 10, "side_checked={side_checked}");
}

#[test]
fn floor_mesh_has_slab_uvs_and_stairs_clear_beams_and_turnstiles() {
    let &(station, ref plan) = PLANS
        .iter()
        .find(|(s, _)| s.stop == "635")
        .expect("14 St-Union Sq");
    let built = interior(plan, station, NOW);
    let Some(bevy_mesh::VertexAttributeValues::Float32x2(uvs)) =
        built.floor.attribute(bevy_mesh::Mesh::ATTRIBUTE_UV_0)
    else {
        panic!("floor mesh missing UV_0");
    };
    assert!(!uvs.is_empty());
    assert!(uvs.iter().any(|uv| uv[0] != 0.0 || uv[1] != 0.0));

    // Verify beam clipping removes any span crossing a stairwell.
    for hall in &plan.halls {
        let y = hall.floor + hall.height - 0.12;
        let [left, right] = &hall.walls;
        for ((p, _), (q, _)) in spaced(left, 4.57).zip(spaced(right, 4.57)) {
            for [a, b] in interior::clip_beam_against_stairs(p, q, y, &plan.runs) {
                for run in &plan.runs {
                    if run.foot() < y + 0.5 && run.top.y > y - 0.5 {
                        let quad = run.plan(0.0, run.length, run.half);
                        assert!(inside(a, b, &quad).is_none(), "beam clips stair in 635");
                    }
                }
            }
        }
    }

    // Verify turnstiles keep clear of street stair feet.
    for (p, _) in plan.turnstiles() {
        for run in plan.runs.iter().filter(|r| r.street.is_some()) {
            let foot = run.at(run.length, 0.0, 0.0).xz();
            let d = p - foot;
            if run.along.perp_dot(d).abs() < run.half + 0.5 && run.along.dot(d) > 0.0 {
                assert!(run.along.dot(d) >= 1.35, "turnstile too close: {d:?}");
            }
        }
    }
}
