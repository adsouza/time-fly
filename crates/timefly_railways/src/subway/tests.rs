use super::*;
use std::sync::LazyLock;
use timefly_core::flight::underground::Cavity;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::frame::RegionFrame;
use timefly_core::transport::subway::{Opening, stations};

/// A street that climbs a little to the north, and rolls.
fn ground(p: DVec2) -> f64 {
    12.0 - p.y * 0.002 + (p.x / 90.0).sin() * 0.4
}

/// Every station on that ground.
static PLANS: LazyLock<Vec<(&'static Station, Plan)>> = LazyLock::new(|| {
    let center = geo_to_render(latlon_to_geo(40.7, -74.0));
    let basis = RegionFrame { center }.basis();
    stations()
        .iter()
        .map(|s| (s, Plan::new(s, &s.site(&basis).unwrap(), ground)))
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
                for o in obstacles {
                    if let Some(push) = o.contact(p, RADIUS_M) {
                        p += push.normal * push.depth_m;
                    }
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
            // And over its railings from above.
            let above = at(3.0, 5.0);
            let (_, left) = walk(&cavity, &close, above, &[at(3.0, 0.3)]);
            if left > 0.5 {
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
            let close = near(&obstacles, start, 60.0);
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
    for stop in ["634", "A32", "725", "R20"] {
        let (station, plan) = PLANS.iter().find(|(s, _)| s.stop == stop).unwrap();
        for year in [1929, 1950, 2026] {
            let era = Era {
                year: CalendarYear(year),
            };
            let inside = interior(plan, station, era);
            let count = |m: &bevy_mesh::Mesh| m.count_vertices();
            assert!(count(&inside.tiled) > 500, "{}", station.name);
            assert!(
                count(&inside.plain) < 260_000,
                "{} {}",
                station.name,
                count(&inside.plain)
            );
            assert!(count(&inside.glow) > 100);
            let out = street(plan, station, era);
            assert!(count(&out.iron) > 1_000 && count(&out.globes) > 0);
        }
        assert!(plan.walls.len() > 8);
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
