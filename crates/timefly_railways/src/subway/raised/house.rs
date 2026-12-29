//! The station house under the tracks, the stairs between it and the platforms, and the covered
//! ones up from the street.

use bevy_math::{Vec2, Vec3};
use timefly_core::transport::elevated::Station;

use super::super::letters;
use super::super::paint::{ALL, dim, rgb};
use super::super::posters::facing;
use super::works::{Works, corners, strips};
use super::{
    CEILING_M, Climb, Door, Flight, House, LANDING_M, Level, Porch, STAIR_HALF_M, TOP_M, Well,
    left, up,
};

const DOOR_M: f32 = 2.2;
const RAILING_M: f32 = 1.05;
/// How high (m) over the steps the roof of a street stair is.
const ROOF_M: f32 = 2.3;

/// The house, with the landings beside it.
pub(super) fn house(works: &mut Works, level: &Level, house: &House) {
    let axis = &level.axis;
    let ceiling = level.rails - CEILING_M;
    let look = works.look;
    let (along, across) = ([house.from, house.to], [house.low, house.high]);
    let length = house.to - house.from;
    let whole = |_: [f32; 4]| [true; 4];
    for piece in strips(axis, along, across, &[], length) {
        let floor = corners(axis, piece, house.floor);
        works.plate(
            floor,
            0.35,
            [rgb(0x8d_89_80), dim(look.iron, 0.8)],
            whole(piece),
        );
    }
    // Its ceiling, open where the stairs go up.
    for piece in strips(axis, along, across, &house.shafts, length) {
        let top = corners(axis, piece, ceiling + 0.12);
        works.plate(top, 0.12, [look.roof, dim(look.wall, 0.95)], whole(piece));
    }
    for wall in 0..4 {
        let (a, b) = if wall < 2 {
            (house.from, house.to)
        } else {
            (house.low, house.high)
        };
        side(works, level, house, wall, [a, b], ceiling);
    }
    for shaft in &house.shafts {
        shaft_walls(works, level, shaft, ceiling);
    }
    for p in &house.porches {
        porch(works, level, p, house.floor);
    }
    let middle = (house.low + house.high) / 2.0;
    for share in [0.25, 0.75] {
        let s = house.from + length * share;
        for t in [(house.low + middle) / 2.0, (house.high + middle) / 2.0] {
            works.lamp(up(axis.at(s, t), ceiling - 0.06), axis.dir(s));
        }
    }
}

/// The landing at the foot of a stair outside the house.
fn porch(works: &mut Works, level: &Level, porch: &Porch, floor: f32) {
    let axis = &level.axis;
    let (low, high) = (porch.wall.min(porch.outer), porch.wall.max(porch.outer));
    let plan = corners(axis, [porch.from, porch.to, low, high], floor);
    let look = works.look;
    works.plate(plan, 0.22, [look.boards, dim(look.iron, 0.7)], [true; 4]);
    let at = |s: f32, t: f32| up(axis.at(s, t), floor);
    works.railing(
        at(porch.from, porch.outer),
        at(porch.to, porch.outer),
        RAILING_M,
    );
    let behind = if porch.forward { porch.from } else { porch.to };
    works.railing(at(behind, porch.wall), at(behind, porch.outer), RAILING_M);
    // Beside the stair's foot, where there is a gap between it and the house.
    let on = porch.from + porch.to - behind;
    let foot =
        porch.outer + (porch.wall - porch.outer).signum() * 2.0 * (super::FLIGHT_HALF_M + 0.06);
    if (porch.wall - foot) * (porch.wall - porch.outer) > 0.0 {
        works.railing(at(on, porch.wall), at(on, foot), RAILING_M);
    }
}

/// The sides of the stair's way from the ceiling up to the platform.
fn shaft_walls(works: &mut Works, level: &Level, shaft: &Well, ceiling: f32) {
    let axis = &level.axis;
    let high = level.rails + TOP_M - 0.02;
    let colour = works.look.wall;
    for t in [shaft.low - 0.03, shaft.high + 0.03] {
        let ends = [axis.at(shaft.from, t), axis.at(shaft.to, t)];
        works.wall(ends, 0.06, [ceiling, high], colour);
    }
    let end = if shaft.forward { shaft.to } else { shaft.from };
    let ends = [axis.at(end, shaft.low), axis.at(end, shaft.high)];
    works.wall(ends, 0.06, [ceiling, high - 0.3], colour);
    // Over the steps the way slopes up with them to the platform's opening.
    let begin = if shaft.forward { shaft.from } else { shaft.to };
    let share = (high - ceiling) / (high - ceiling + super::HEADROOM_M);
    let on = begin + (end - begin) * share;
    let edge = |s: f32, y: f32| [up(axis.at(s, shaft.low), y), up(axis.at(s, shaft.high), y)];
    let ([a, b], [d, c]) = (edge(begin, ceiling), edge(on, high - 0.26));
    works.body.quad([a, b, c, d], dim(colour, 0.8), -Vec3::Y);
}

/// The wall number `wall` of the house, from `a` to `b` along it, with its doorways.
fn side(
    works: &mut Works,
    level: &Level,
    house: &House,
    wall: usize,
    [a, b]: [f32; 2],
    ceiling: f32,
) {
    let look = works.look;
    let at = |x: f32| {
        let (s, t) = house.on_wall(wall, x);
        level.axis.at(s, t)
    };
    let mut doors: Vec<&Door> = house.doors.iter().filter(|d| d.wall == wall).collect();
    doors.sort_by(|p, q| p.at.total_cmp(&q.at));
    let [floor, sill, head] = [0.0, 1.1, 2.2].map(|y| house.floor + y);
    let mut from = a;
    for (to, on, open) in doors
        .iter()
        .map(|d| (d.at - d.half, d.at + d.half, true))
        .chain([(b, b, false)])
    {
        for &[p, q] in stops(level, wall, from, to).array_windows() {
            let ends = [at(p), at(q)];
            works.wall(ends, 0.12, [floor, sill], look.wall);
            works.wall(ends, 0.05, [sill, head], look.pane);
            works.wall(ends, 0.12, [head, ceiling], look.wall);
            let along = up(ends[1] - ends[0], 0.0);
            for y in [floor + 0.15, sill, head] {
                let half = Vec3::new(along.length() / 2.0, 0.06, 0.09);
                works.detail(up((ends[0] + ends[1]) / 2.0, y), along, half, look.band);
            }
            let post = Vec3::new(0.07, (ceiling - floor) / 2.0, 0.09);
            works.detail(up(ends[0], (floor + ceiling) / 2.0), along, post, look.band);
        }
        if open {
            let lintel = [at(to.max(a)), at(on.min(b))];
            works.wall(lintel, 0.12, [floor + DOOR_M, ceiling], look.wall);
        }
        from = from.max(on);
    }
}

/// Where a stretch of a wall's bays begin and end.
fn stops(level: &Level, wall: usize, from: f32, to: f32) -> Vec<f32> {
    if to - from < 0.05 {
        return Vec::new();
    }
    if wall < 2 {
        return level.axis.stops(from, to, 2.4);
    }
    let n = ((to - from) / 2.4).ceil();
    (0..=n as u32)
        .map(|i| from + (to - from) * i as f32 / n)
        .collect()
}

/// A flight inside the station, with its hand rails up to the floor it goes through.
pub(super) fn flight(works: &mut Works, flight: &Flight) {
    works.steps(flight, rgb(0x6f_6c_66));
    let half = flight.half - 0.03;
    let until = flight.run * (1.0 - 1.1 / flight.rise).max(0.2);
    for v in [-half, half] {
        works.railing(flight.at(0.0, v, 0.0), flight.at(until, v, 0.0), 0.95);
    }
}

/// A stair up from the sidewalk, its roof, and the bridge to the house.
pub(super) fn climb(works: &mut Works, climb: &Climb, station: &Station) {
    let look = works.look;
    let last = climb.flights.len() - 1;
    for (i, flight) in climb.flights.iter().enumerate() {
        works.steps(flight, rgb(0x83_80_79));
        for v in [-flight.half, flight.half] {
            works.railing(
                flight.at(0.0, v, 0.0),
                flight.at(flight.run, v, 0.0),
                RAILING_M,
            );
        }
        if i == last {
            stair_roof(works, flight);
        } else {
            turn(works, flight, climb.flights[i + 1].foot, climb.ground);
        }
    }
    let top = climb.flights[last];
    let way = top.way;
    let side = left(way);
    let bridge = climb.door - climb.landing;
    let dir = bridge.normalize_or(way);
    // The landing, open towards the stair and the bridge.
    let head = Vec2::new(top.head().x, top.head().z);
    let corner = |u: f32, v: f32| head + way * u + side * v;
    let half = STAIR_HALF_M;
    let square = [
        corner(0.0, -half),
        corner(LANDING_M, -half),
        corner(LANDING_M, half),
        corner(0.0, half),
    ];
    let boards = [look.boards, dim(look.iron, 0.7)];
    works.plate(square.map(|p| up(p, climb.floor)), 0.22, boards, [true; 4]);
    let roof = [look.roof, dim(look.wall, 0.8)];
    works.plate(
        square.map(|p| up(p, climb.floor + ROOF_M + 0.08)),
        0.08,
        roof,
        [true; 4],
    );
    for (a, b, out) in [
        (square[0], square[1], -side),
        (square[1], square[2], way),
        (square[2], square[3], side),
    ] {
        if dir.dot(out) < 0.45 {
            works.railing(up(a, climb.floor), up(b, climb.floor), RAILING_M);
        }
    }
    for p in square {
        let foot = up(p, climb.ground - 0.6);
        // The bridge may leave across a corner, which then has no post over the floor.
        let from = p - climb.landing;
        let in_the_way = from.dot(dir) > 0.0 && from.dot(left(dir)).abs() < 0.7;
        let top = if in_the_way { 0.0 } else { ROOF_M };
        works.post(foot, climb.floor + top, 0.08, way, look.iron);
    }
    bridge_to(works, climb, dir);
    sign(works, &climb.flights[0], station);
}

/// The bridge from the landing to the house's doorway.
fn bridge_to(works: &mut Works, climb: &Climb, dir: Vec2) {
    let look = works.look;
    let long = climb.landing.distance(climb.door);
    let begins = LANDING_M / 2.0;
    if long < begins + 0.05 {
        return;
    }
    let (half, aside) = (STAIR_HALF_M, left(dir));
    let corner = |u: f32, v: f32| climb.landing + dir * u + aside * v;
    // A little of it lies on the landing and in the doorway, so that no gap shows at an angle.
    let on = long + 0.06;
    let plan = [
        corner(begins - 0.3, -half),
        corner(on, -half),
        corner(on, half),
        corner(begins - 0.3, half),
    ];
    let boards = [look.boards, dim(look.iron, 0.7)];
    works.plate(
        plan.map(|p| up(p, climb.floor - 0.01)),
        0.2,
        boards,
        [true; 4],
    );
    let roof = [look.roof, dim(look.wall, 0.8)];
    works.plate(
        plan.map(|p| up(p, climb.floor + ROOF_M + 0.05)),
        0.08,
        roof,
        [true; 4],
    );
    for v in [-half, half] {
        let (a, b) = (corner(begins + 0.25, v), corner(long, v));
        works.railing(up(a, climb.floor), up(b, climb.floor), RAILING_M);
        let n = (long / 3.5).ceil() as usize;
        for i in 1..n {
            let p = a.lerp(b, i as f32 / n as f32);
            works.post(
                up(p, climb.floor),
                climb.floor + ROOF_M,
                0.05,
                dir,
                look.iron,
            );
        }
    }
    works.lamp(
        up(corner(long / 2.0, 0.0), climb.floor + ROOF_M - 0.08),
        dir,
    );
}

/// The landing where a stair turns back on itself, from the head of `flight` to `next`.
fn turn(works: &mut Works, flight: &Flight, next: Vec3, ground: f32) {
    let look = works.look;
    let head = flight.head();
    let (way, over) = (up(flight.way, 0.0), next - head);
    let over = Vec3::new(over.x, 0.0, over.z);
    let edge = over.normalize_or_zero() * flight.half;
    let (a, b) = (head - edge, head + over + edge);
    let far = way * LANDING_M;
    let plan = [a, b, b + far, a + far].map(|p| Vec3::new(p.x, head.y, p.z));
    let boards = [look.boards, dim(look.iron, 0.7)];
    works.plate(plan, 0.2, boards, [true; 4]);
    for (a, b) in [(plan[1], plan[2]), (plan[2], plan[3]), (plan[3], plan[0])] {
        works.railing(a, b, RAILING_M);
    }
    for p in plan {
        let foot = Vec3::new(p.x, ground - 0.6, p.z);
        works.post(foot, head.y, 0.08, flight.way, look.iron);
    }
}

/// The roof that follows the steps up, on its posts.
fn stair_roof(works: &mut Works, flight: &Flight) {
    let look = works.look;
    let half = flight.half + 0.12;
    let c = [
        (-0.3, -half),
        (flight.run + 0.1, -half),
        (flight.run + 0.1, half),
        (-0.3, half),
    ];
    let plan = c.map(|(u, v)| flight.at(u, v, ROOF_M + 0.08));
    works.plate(plan, 0.08, [look.roof, dim(look.wall, 0.8)], [true; 4]);
    let n = (flight.run / 2.6).ceil() as usize;
    for i in 0..n {
        let u = 0.08 + flight.run * i as f32 / n as f32;
        for v in [-flight.half, flight.half] {
            let foot = flight.at(u, v, 0.0);
            works.post(foot, foot.y + ROOF_M, 0.045, flight.way, look.iron);
        }
    }
    let (u, along) = (flight.run / 2.0, flight.way);
    works.lamp(flight.at(u, 0.0, ROOF_M - 0.1), along);
}

/// The station's name over the foot of the stair.
fn sign(works: &mut Works, flight: &Flight, station: &Station) {
    let name = letters::shown(&station.name, 20);
    let half = Vec2::new(STAIR_HALF_M + 0.25, 0.2);
    // Under the roof of the last flight, or over the foot of the first of several.
    let centre = flight.at(-0.34, 0.0, ROOF_M + 0.24);
    let across = up(left(flight.way), 0.0);
    let out = -up(flight.way, 0.0);
    works.board(facing(centre, across, out), half, &name);
    works.block(
        centre + up(flight.way, 0.0) * 0.06,
        across,
        Vec3::new(half.x, half.y, 0.03),
        works.look.band,
        ALL,
    );
}
