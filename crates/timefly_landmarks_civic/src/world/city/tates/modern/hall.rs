//! The Turbine Hall: steel uprights and cranes from the station, and since 2000 the ramp, the
//! bridge and the glowing boxes of glass on its north side.
use super::*;

const FLOORING: Colour = [112, 110, 106];
const GLOW: Colour = [226, 228, 214];
const CRANE: Colour = [170, 126, 44];

/// Where the ramp reaches the floor, and its sides.
const RAMP_END: f32 = -40.;
const RAMP_Z: [f32; 2] = [-29., -12.6];
/// The bridge's half width, and its deck's depth.
const BRIDGE: f32 = 8.;
/// The rails that the cranes run on.
const RAIL: f32 = 19.;

const HALL: Hall = Hall {
    wing: [WEST, EAST, WING_Z[0], WING_Z[1]],
    hall: [HALL_X[0], HALL_X[1], HALL_Z[0], HALL_Z[1]],
    y: [STREET, CEILING],
    top: ROOF,
    ways: [&[], &[], WEST_DOORS, &[]],
    foot: STREET,
    stone: BRICKWORK,
    lining: CONCRETE,
    paving: FLOORING,
};

pub(super) fn draw(s: &mut Site, age: Age) {
    let mut hall = HALL;
    if age == Age::Gallery {
        hall.y[0] = PIT;
        hall.ways[0] = THROUGH;
    } else {
        hall.lining = [150, 140, 118];
    }
    hall.build_on(&mut s.m, PIT - 1.6);
    // Over so long a hall the roof's lining is a board of its own.
    let [x0, x1, z0, z1] = hall.hall;
    deco_box(
        &mut s.m,
        [84, 82, 80],
        v(x0, CEILING - 0.12, z0),
        v(x1, CEILING, z1),
    );
    s.m.hang_doors(DOORS, false, WEST_DOORS, [WEST + 0.8, 1.], STREET);
    steel(s, hall.y[0]);
    ends(s);
    if age == Age::Gallery {
        ramp(s);
        bridge(s);
        boxes(s);
        flyer::draw(s, v(41., 9.5, (HALL_Z[0] + HALL_Z[1]) / 2.));
    }
    lights(s, age, hall.room_and([2.1, 0.1, 1.3, 0.]));
}

/// The uprights down both sides, the rails and cranes on them, and the roof's frames and lights.
fn steel(s: &mut Site, floor: f32) {
    let [x0, x1] = HALL_X;
    let [z0, z1] = HALL_Z;
    let n = 19;
    let step = (x1 - x0) / n as f32;
    for k in 0..n {
        let x = x0 + step * (k as f32 + 0.5);
        for (z, way) in [(z0, 1.), (z1, -1.)] {
            // The way into the galleries is between two uprights.
            let foot = if way > 0. && x.abs() < 10.5 {
                6.2
            } else {
                floor
            };
            for (deep, half) in [([0., 0.9], 0.09), ([0., 0.1], 0.36), ([0.8, 0.9], 0.36)] {
                let [a, b] = deep.map(|d| z + way * d);
                deco_box(
                    &mut s.m,
                    STEELWORK,
                    v(x - half, foot, a.min(b)),
                    v(x + half, CEILING, a.max(b)),
                );
            }
            let at = v(x, (foot + CEILING) / 2., z + way * 0.45);
            s.m.collide(at, v(0.72, CEILING - foot, 0.9));
        }
        // A frame across the roof.
        let (y, top) = (CEILING - 2.2, CEILING - 0.2);
        let r = if s.full() { 0.1 } else { 0.14 };
        let webs = if s.full() { 10 } else { 4 };
        let part = s.m.part(STEELWORK);
        crate::parts::wire(part, v(x, y, z0 + 0.9), v(x, y, z1 - 0.9), r);
        for j in 0..webs {
            let at = |j: usize| {
                let t = j as f32 / webs as f32;
                v(
                    x,
                    if j.is_multiple_of(2) { top } else { y },
                    z0 + 0.9 + (z1 - z0 - 1.8) * t,
                )
            };
            crate::parts::wire(part, at(j), at(j + 1), 0.6 * r);
        }
    }
    for (z, way) in [(z0, 1.), (z1, -1.)] {
        let [a, b] = [z + way * 0.9, z + way * 1.5];
        solid_box(
            &mut s.m,
            STEELWORK,
            v(x0, RAIL - 0.9, a.min(b)),
            v(x1, RAIL, a.max(b)),
        );
    }
    for x in [-30., 24.] {
        crane(s, x);
    }
    // Two long strips of roof lights.
    for z in [z0 + 6.2, z1 - 6.2] {
        let y = CEILING - 0.2;
        let ring = [
            v(x0 + 3., y, z - 1.7),
            v(x1 - 3., y, z - 1.7),
            v(x1 - 3., y, z + 1.7),
            v(x0 + 3., y, z + 1.7),
        ];
        face(s.m.part(DAY), &ring, Vec3::NEG_Y);
    }
}

/// A travelling crane over the hall at `x`.
fn crane(s: &mut Site, x: f32) {
    let [z0, z1] = [HALL_Z[0] + 1., HALL_Z[1] - 1.];
    for side in [-1.4, 1.4] {
        let (lo, hi) = (
            v(x + side - 0.25, RAIL, z0),
            v(x + side + 0.25, RAIL + 1.3, z1),
        );
        solid_box(&mut s.m, CRANE, lo, hi);
    }
    let z = z0 + 6.;
    solid_box(
        &mut s.m,
        STEELWORK,
        v(x - 1.6, RAIL + 1.3, z - 1.2),
        v(x + 1.6, RAIL + 2., z + 1.2),
    );
    s.rod(STEELWORK, v(x, RAIL + 1.3, z), v(x, RAIL - 2.6, z), 0.07);
    s.block(STEELWORK, [x, z, 0.5, 0.5], RAIL - 3.4, RAIL - 2.6);
}

/// The tall windows at both ends, bright from within.
fn ends(s: &mut Site) {
    let z = (HALL_Z[0] + HALL_Z[1]) / 2.;
    for (x, out) in [(HALL_X[0], 1.), (HALL_X[1], -1.)] {
        let end = Wall::new([x, z], [out, 0.], s.lod);
        for u in bays(17., 5) {
            end.pane(
                s.m.part(DAY),
                Opening::new(u, 1.8, 8.5, 22.4, Head::Flat),
                0.05,
            );
            let panes = s.steps(6, 3, 1);
            let bars = s.m.part(STEELWORK);
            for k in 1..panes {
                let y = 8.5 + 13.9 * k as f32 / panes as f32;
                end.rib(bars, [u - 0.9, u + 0.9], [y - 0.07, y + 0.07], 0.12);
            }
        }
    }
}

/// The broad ramp from the west doors down to the floor.
fn ramp(s: &mut Site) {
    let x0 = HALL_X[0];
    let [z0, z1] = RAMP_Z;
    let land = x0 + 7.;
    let foot = PIT - 0.4;
    solid_box(
        &mut s.m,
        FLOORING,
        v(x0, foot, HALL_Z[0]),
        v(land, STREET, HALL_Z[1]),
    );
    let long = RAMP_END - land;
    let top = [
        v(land, STREET, z0),
        v(RAMP_END, PIT + 0.03, z0),
        v(RAMP_END, PIT + 0.03, z1),
        v(land, STREET, z1),
    ];
    let part = s.m.part(CONCRETE);
    face(part, &top, Vec3::Y);
    for z in [z0, z1] {
        let side = [v(land, foot, z), v(RAMP_END, PIT, z), v(land, STREET, z)];
        face(part, &side, Vec3::Z * (z - (z0 + z1) / 2.));
    }
    let n = 14;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let high = STREET + (PIT - STREET) * t;
        let at = v(land + long * t, (foot + high) / 2., (z0 + z1) / 2.);
        s.m.collide(at, v(long / n as f32, high - foot, z1 - z0));
    }
    // A low wall down each side of it.
    for z in [z0 - 0.3, z1] {
        let ring = [
            v2(land, STREET),
            v2(RAMP_END, PIT),
            v2(RAMP_END, PIT + 1.),
            v2(land, STREET + 1.),
        ];
        let part = s.m.part(FLOORING);
        for (at, out) in [(z, Vec3::NEG_Z), (z + 0.3, Vec3::Z)] {
            face(part, &ring.map(|p| v(p.x, p.y, at)), out);
        }
        let lid = [
            v(land, STREET + 1., z),
            v(RAMP_END, PIT + 1., z),
            v(RAMP_END, PIT + 1., z + 0.3),
            v(land, STREET + 1., z + 0.3),
        ];
        face(part, &lid, Vec3::Y);
    }
}

/// The bridge at the street's level, across the middle of the hall.
fn bridge(s: &mut Site) {
    let [z0, z1] = HALL_Z;
    let (lo, hi) = (v(-BRIDGE, STREET - 0.7, z0), v(BRIDGE, STREET, z1));
    solid_box(&mut s.m, STEELWORK, lo, hi);
    deco_box(
        &mut s.m,
        FLOORING,
        v(-BRIDGE, STREET, z0),
        v(BRIDGE, STREET + 0.02, z1),
    );
    for x in [-BRIDGE, BRIDGE] {
        rail(s, v(x, STREET, z0 + 1.), v(x, STREET, z1 - 0.9));
        for z in [z0 + 6., z1 - 6.] {
            let c = v2(x - x.signum() * 0.8, z);
            crate::interiors::column(&mut s.m, STEELWORK, c, 0.3, [PIT, STREET - 0.7], 8);
        }
    }
}

/// A rail with its uprights from `a` to `b`.
pub(super) fn rail(s: &mut Site, a: Vec3, b: Vec3) {
    let up = Vec3::Y * 1.05;
    let lines = if s.full() { 4 } else { 1 };
    let n = (a.distance(b) / 2.) as usize;
    let part = s.m.part(STEELWORK);
    for k in 0..lines {
        let y = up * (1. - 0.25 * k as f32);
        crate::parts::wire(part, a + y, b + y, if k == 0 { 0.045 } else { 0.02 });
    }
    if lines > 1 {
        for k in 0..=n {
            let p = a.lerp(b, k as f32 / n as f32);
            crate::parts::wire(part, p, p + up, 0.035);
        }
    }
}

/// The boxes of glass that the galleries look into the hall from, lit from within.
fn boxes(s: &mut Site) {
    let z = HALL_Z[0];
    for x in [-62.6, -38.4, -14.2, 26.1, 50.3] {
        for (y, w) in [(7.2, 13.), (13., 9.5)] {
            let (lo, hi) = (v(x - w / 2., y, z), v(x + w / 2., y + 3.2, z + 2.2));
            solid_box(&mut s.m, GLOW, lo, hi);
            for edge in [y - 0.3, y + 3.2] {
                deco_box(
                    &mut s.m,
                    EBONY,
                    v(lo.x - 0.15, edge, z),
                    v(hi.x + 0.15, edge + 0.3, z + 2.35),
                );
            }
            let n = if s.full() { 6 } else { 2 };
            for k in 0..=n {
                let u = lo.x + w * k as f32 / n as f32;
                deco_box(
                    &mut s.m,
                    EBONY,
                    v(u - 0.05, y, z + 2.),
                    v(u + 0.05, y + 3.2, z + 2.27),
                );
            }
        }
    }
}

fn lights(s: &mut Site, age: Age, room: [Vec3; 2]) {
    let z = (HALL_Z[0] + HALL_Z[1]) / 2.;
    let strength = match age {
        Age::Gallery => 0.95,
        Age::Power => 0.85,
        _ => 0.38,
    };
    for k in 0..6 {
        let x = -67.5 + 25.6 * k as f32;
        daylight(s, strength, v(x, 15.5, z), 27., room);
        if age == Age::Gallery {
            lamp(s, 0.5, v(x, 2.2, z), 15., room);
        }
    }
    for door in s.m.doors.clone().iter().skip(1).step_by(3) {
        s.m.light_doorway(door);
    }
}
