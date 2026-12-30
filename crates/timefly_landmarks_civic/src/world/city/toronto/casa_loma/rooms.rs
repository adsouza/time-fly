//! The rooms along the corridor to the conservatory, and the oak room west of the hall.
use super::*;

/// The library's and the dining room's doors, and the study's.
const LIBRARY_WAY: &[[f32; 3]] = &[[-1.7, 0.1, 3.9]];
const DINING_WAY: &[[f32; 3]] = &[[7.7, 9.5, 3.9]];
const SOUTH_WAYS: &[[f32; 3]] = &[LIBRARY_WAY[0], DINING_WAY[0]];
const LIBRARY_BAY: &[[f32; 3]] = &[[-4.3, -0.4, CEILING - 0.2]];
const TERRACE_WAY: &[[f32; 3]] = &[[7.7, 9.5, 4.]];
/// Where the corridor's vault springs, and its crown.
const SPRING: f32 = 3.7;
const CROWN: f32 = 5.1;

const ALLEY: Hall = Hall {
    wing: [-5.3, 18.9, 2.8, 7.],
    hall: [-5.3, 18.9, ALLEY_Z[0], ALLEY_Z[1]],
    y: [FLOOR, 5.2],
    top: 5.5,
    ways: [LIBRARY_WAY, SOUTH_WAYS, &[], &[]],
    foot: FLOOR,
    stone: PLASTER,
    lining: PLASTER,
    paving: BOARDS,
};
const LIBRARY: Hall = Hall {
    wing: [-5.3, 3.6, 7., RANGE_Z[1]],
    hall: [-4.7, 3.1, 7.4, 14.8],
    y: [FLOOR, CEILING],
    top: EAVES,
    ways: [LIBRARY_WAY, LIBRARY_BAY, &[], &[]],
    foot: FLOOR,
    stone: SANDSTONE,
    lining: PLASTER,
    paving: OAK_LIGHT,
};
const DINING: Hall = Hall {
    wing: [3.6, 19., 7., 18.7],
    hall: [4.1, 13.1, 7.4, 18.],
    y: [FLOOR, CEILING],
    top: 5.5,
    ways: [DINING_WAY, TERRACE_WAY, &[], &[]],
    foot: FLOOR,
    stone: SANDSTONE,
    lining: PLASTER,
    paving: OAK_LIGHT,
};
const STUDY: Hall = Hall {
    wing: [-5.3, 3.4, RANGE_Z[0], 2.8],
    hall: [-4.8, 2.9, -3.7, 2.4],
    y: [FLOOR, CEILING - 0.3],
    top: EAVES,
    ways: [&[], LIBRARY_WAY, &[], &[]],
    foot: FLOOR,
    stone: SANDSTONE,
    lining: PLASTER,
    paving: OAK,
};
const OAK_ROOM: Hall = Hall {
    wing: [-31.7, -19.1, 3.6, 15.],
    hall: [-27.2, -19.7, 4.2, 14.4],
    y: [FLOOR, CEILING],
    top: EAVES,
    ways: [&[], &[], &[], OAK_WAY],
    foot: FLOOR,
    stone: SANDSTONE,
    lining: PLASTER,
    paving: OAK_LIGHT,
};

pub(super) fn draw(s: &mut Site) {
    alley(s);
    library(s);
    dining(s);
    study(s);
    oak_room(s);
}

/// The lamp of a whole room, with the depth of its doorways to the north and south.
fn light(s: &mut Site, hall: &Hall, strength: f32, at: Vec3, reach: f32) {
    let [x0, x1, z0, z1] = hall.hall;
    lamp(s, strength, at, reach, [x0, x1, z0 - 0.2, z1 + 0.2], hall.y);
}

/// Peacock Alley: oak walls and a plaster vault, all the way to the conservatory's bronze doors.
fn alley(s: &mut Site) {
    ALLEY.build(&mut s.m);
    let [x0, x1, z0, z1] = ALLEY.hall;
    let oak = [OAK, OAK_LIGHT];
    let y = [FLOOR, SPRING];
    let up = south(s, z0);
    let down = north(s, z1);
    panels(s, up, [x0, LIBRARY_WAY[0][0]], y, oak);
    panels(s, up, [LIBRARY_WAY[0][1], x1], y, oak);
    for u in [
        [x0, LIBRARY_WAY[0][0]],
        [LIBRARY_WAY[0][1], DINING_WAY[0][0]],
        [DINING_WAY[0][1], x1],
    ] {
        panels(s, down, u, y, oak);
    }
    vault(s, [x0, x1], [z0, z1]);
    for k in 0..4 {
        let x = x0 + (x1 - x0) * (k as f32 + 0.5) / 4.;
        let at = v(x, 4.1, (z0 + z1) / 2.);
        s.roundel(
            [246, 226, 178],
            [at.x, at.z],
            &[(0.1, 4.), (0.24, 4.2), (0.1, 4.4)],
        );
        wire(s.m.part(IRON), at, at.with_y(CROWN), 0.03);
        lamp(
            s,
            0.6,
            at - Vec3::Y * 0.4,
            4.5,
            [x0, x1, z0 - 0.3, z1 + 0.3],
            ALLEY.y,
        );
    }
}

/// A shallow round vault with a rib over every third metre.
fn vault(s: &mut Site, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2]) {
    let n = s.steps(10, 6, 0);
    let mid = (z0 + z1) / 2.;
    let arc = |k: usize, lift: f32| {
        let a = PI * k as f32 / n as f32;
        let r = (z1 - z0) / 2.;
        v2(
            mid - r * a.cos(),
            SPRING + (CROWN - SPRING) * a.sin() - lift,
        )
    };
    let part = s.m.part(PLASTER);
    let strip = |b: &mut crate::geometry::Builder, x: [f32; 2], k: usize, lift: f32| {
        let [p, q] = [arc(k, lift), arc(k + 1, lift)];
        let ring = [
            v(x[0], p.y, p.x),
            v(x[1], p.y, p.x),
            v(x[1], q.y, q.x),
            v(x[0], q.y, q.x),
        ];
        let c = (p + q) / 2.;
        face(b, &ring, v(0., FLOOR - c.y, mid - c.x));
    };
    for k in 0..n {
        strip(part, [x0, x1], k, 0.);
    }
    let part = s.m.part(TRIM);
    for j in 0..8 {
        let x = x0 + (x1 - x0) * (j as f32 + 0.5) / 8.;
        for k in 0..n {
            strip(part, [x - 0.14, x + 0.14], k, 0.06);
        }
    }
    for k in 0..n {
        let [p, q] = [arc(k, 0.), arc(k + 1, 0.)];
        let (lo, hi) = (p.y.min(q.y), 5.3);
        s.m.collide(
            v((x0 + x1) / 2., (lo + hi) / 2., (p.x + q.x) / 2.),
            v(x1 - x0, hi - lo, (q.x - p.x).abs()),
        );
    }
}

/// Bays of books from `u[0]` to `u[1]` along a wall, `y[0]` to `y[1]`.
fn shelves(s: &mut Site, side: Side, u: [f32; 2], y: [f32; 2]) {
    let deep = 0.4;
    let [p, q] = [
        side.wall.point(side.at(u[0]), y[0], 0.),
        side.wall.point(side.at(u[1]), y[1], deep),
    ];
    let [lo, hi] = [p.min(q), p.max(q)];
    solid_box(&mut s.m, MAHOGANY, lo, hi);
    let bays = ((u[1] - u[0]) / 1.3).round().max(1.) as usize;
    let rows = 5;
    let (w, h) = (
        (u[1] - u[0]) / bays as f32,
        (y[1] - y[0] - 0.7) / rows as f32,
    );
    side.rib(
        s,
        MAHOGANY_LIGHT,
        u,
        [y[1] - 0.25, y[1] + 0.05],
        deep + 0.12,
    );
    let spines: [Colour; 4] = [[112, 42, 38], [58, 70, 52], [150, 116, 66], [48, 54, 80]];
    for b in 0..bays {
        let a = u[0] + w * b as f32;
        side.rib(s, MAHOGANY_LIGHT, [a, a + 0.09], [y[0], y[1]], deep + 0.08);
        for r in 0..rows {
            let foot = y[0] + 0.45 + h * r as f32;
            side.patch(
                s,
                SOOT,
                [a + 0.09, a + w],
                [foot, foot + h - 0.07],
                deep + 0.01,
            );
            let runs = s.steps(9, 1, 0);
            for k in 0..runs {
                let t = |k: usize| a + 0.12 + (w - 0.18) * k as f32 / runs as f32;
                let high = h * (0.62 + 0.07 * ((b * 5 + r * 3 + k * 7) % 4) as f32);
                let c = spines[(b * 3 + r + k * 5) % 4];
                side.patch(
                    s,
                    c,
                    [t(k), t(k + 1) - 0.03],
                    [foot, foot + high],
                    deep + 0.03,
                );
            }
        }
    }
}

/// Bands of plaster on a ceiling, `n` each way.
pub(super) fn ceiling(s: &mut Site, hall: &Hall, n: [usize; 2]) {
    let [x0, x1, z0, z1] = hall.hall;
    let y = hall.y[1];
    for k in 0..=n[0] {
        let x = x0 + (x1 - x0) * k as f32 / n[0] as f32;
        deco_box(
            &mut s.m,
            TRIM,
            v(x - 0.08, y - 0.16, z0),
            v(x + 0.08, y - 0.04, z1),
        );
    }
    for k in 0..=n[1] {
        let z = z0 + (z1 - z0) * k as f32 / n[1] as f32;
        deco_box(
            &mut s.m,
            TRIM,
            v(x0, y - 0.15, z - 0.08),
            v(x1, y - 0.04, z + 0.08),
        );
    }
}

/// The library: bookcases round the walls and a herringbone floor.
fn library(s: &mut Site) {
    LIBRARY.build(&mut s.m);
    let [x0, x1, z0, z1] = LIBRARY.hall;
    herringbone(s, LIBRARY.hall);
    let y = [FLOOR, 4.2];
    let up = south(s, z0);
    shelves(s, up, [x0, LIBRARY_WAY[0][0] - 0.15], y);
    shelves(s, up, [LIBRARY_WAY[0][1] + 0.15, x1], y);
    let w = east(s, x0);
    shelves(s, w, [z0 + 0.4, 9.7], y);
    shelves(s, w, [12.9, z1], y);
    let e = west(s, x1);
    shelves(s, e, [z0 + 0.4, z1], y);
    fireplace(s, w, 11.3, FLOOR, TRIM);
    hall::tall_bay(s, [-5.1, 0.4], [FLOOR, CEILING], 3);
    hall::reveal(s, LIBRARY_BAY[0]);
    ceiling(s, &LIBRARY, [5, 5]);
    table(s, v(0.4, FLOOR, 11.4), [2.4, 1.2], MAHOGANY);
    for e in [-1., 1.] {
        chair(s, v(0.4, FLOOR, 11.4 + e), [0., -e], [MAHOGANY, CRIMSON]);
    }
    let at = v(-0.8, 3.9, 11.1);
    ring_light(s, at, 0.5, CEILING);
    light(s, &LIBRARY, 0.75, at - Vec3::Y * 0.3, 6.);
    let bay = [v(-5., FLOOR - 0.1, z1 - 0.1), v(0.3, CEILING + 0.1, 18.4)];
    daylight(s, 0.5, v(-2.35, 3.4, 16.4), 4., bay);
}

/// Short boards laid zigzag.
fn herringbone(s: &mut Site, [x0, x1, z0, z1]: [f32; 4]) {
    let step = [0.6, 1.2, 0.][s.steps(0, 1, 2)];
    if step == 0. {
        return;
    }
    let y = FLOOR + 0.035;
    let part = s.m.part(OAK);
    let columns = ((x1 - x0) / step) as usize;
    for i in 0..columns {
        let xa = x0 + step * i as f32;
        let lean = if i % 2 == 0 { step } else { -step };
        for j in 0..((z1 - z0 - step) / step) as usize {
            let z = z0 + step * (j as f32 + if lean > 0. { 0. } else { 1. });
            let ring = [
                v(xa, y, z),
                v(xa + step, y, z + lean),
                v(xa + step, y, z + lean + step * 0.5),
                v(xa, y, z + step * 0.5),
            ];
            face(part, &ring, Vec3::Y);
        }
    }
}

fn dining(s: &mut Site) {
    DINING.build(&mut s.m);
    let [x0, x1, z0, z1] = DINING.hall;
    let y = [FLOOR, 4.];
    let wood = [OAK, OAK_LIGHT];
    let sides = [
        (south(s, z0), [x0, DINING_WAY[0][0]]),
        (south(s, z0), [DINING_WAY[0][1], x1]),
        (north(s, z1), [x0, TERRACE_WAY[0][0]]),
        (north(s, z1), [TERRACE_WAY[0][1], x1]),
        (east(s, x0), [z0, z1]),
        (west(s, x1), [z0, z1]),
    ];
    for (side, u) in sides {
        panels(s, side, u, y, wood);
    }
    let glass = TWO.within();
    windows(s, north(s, z1), &[5.8, 11.4], 1.6, &[[2.3, 4.5]], glass);
    windows(s, south(s, 18.7), &[5.8, 11.4], 1.6, &[[2.3, 4.5]], TWO);
    fireplace(s, west(s, x1), 12.6, FLOOR, TRIM);
    ceiling(s, &DINING, [6, 7]);
    let at = v(8.6, FLOOR, 12.6);
    table(s, at, [1.5, 5.4], MAHOGANY);
    for k in 0..4 {
        for e in [-1., 1.] {
            let z = 1.35 * (k as f32 - 1.5);
            chair(s, at + v(e * 1.15, 0., z), [-e, 0.], [MAHOGANY, CRIMSON]);
        }
    }
    for z in [-1.4, 0., 1.4] {
        let foot = at + v(0., 0.8, z);
        s.roundel(
            GILT,
            [foot.x, foot.z],
            &[(0.14, foot.y), (0.03, foot.y + 0.1), (0.03, foot.y + 0.45)],
        );
    }
    for z in [10.2, 15.2] {
        let at = v(8.6, 3.9, z);
        ring_light(s, at, 0.55, CEILING);
        light(s, &DINING, 0.55, at - Vec3::Y * 0.3, 5.5);
    }
    s.m.hang_doors(OAK, true, TERRACE_WAY, [18.35, -1.], FLOOR);
}

/// Sir Henry's study, with the hidden door by its fireplace left ajar.
fn study(s: &mut Site) {
    STUDY.build(&mut s.m);
    let [x0, x1, z0, z1] = STUDY.hall;
    let y = [FLOOR, 4.3];
    let wood = [MAHOGANY, MAHOGANY_LIGHT];
    let sides = [
        (south(s, z0), [x0, x1]),
        (north(s, z1), [x0, LIBRARY_WAY[0][0]]),
        (north(s, z1), [LIBRARY_WAY[0][1], x1]),
        (east(s, x0), [z0, z1]),
        (west(s, x1), [z0, z1]),
    ];
    for (side, u) in sides {
        panels(s, side, u, y, wood);
    }
    windows(
        s,
        south(s, z0),
        &[-3.4, 1.8],
        1.4,
        &[[2.1, 4.]],
        TWO.within(),
    );
    let hearth = west(s, x1);
    fireplace(s, hearth, -0.6, FLOOR, TRIM);
    // The dark of the hidden stair, and its panel turned out into the room.
    hearth.patch(s, SOOT, [1.25, 2.05], [FLOOR, 3.1], 0.09);
    let hinge = v(x1 - 0.1, FLOOR, 2.1);
    deco_box(
        &mut s.m,
        MAHOGANY_LIGHT,
        hinge - v(0.75, 0., 0.),
        hinge + v(0., 2., 0.06),
    );
    ceiling(s, &STUDY, [5, 4]);
    let desk = v(-2., FLOOR, -1.4);
    table(s, desk, [1.9, 1.], MAHOGANY);
    chair(s, desk + v(0., 0., -0.95), [0., 1.], [MAHOGANY, CRIMSON]);
    let c = [desk.x + 0.6, desk.z];
    s.roundel(GILT, c, &[(0.12, 1.88), (0.03, 1.95), (0.03, 2.25)]);
    s.roundel([250, 222, 150], c, &[(0.24, 2.2), (0.14, 2.45)]);
    light(s, &STUDY, 0.75, v(-0.9, 3.5, -0.6), 5.);
}

/// The oak room, whose carving took three men two years.
fn oak_room(s: &mut Site) {
    OAK_ROOM.build(&mut s.m);
    let [x0, x1, z0, z1] = OAK_ROOM.hall;
    let y = [FLOOR, 4.5];
    let wood = [OAK_LIGHT, [168, 122, 78]];
    let sides = [
        (south(s, z0), [x0, x1]),
        (north(s, z1), [x0, x1]),
        (east(s, x0), [z0, z1]),
        (west(s, x1), [z0, OAK_WAY[0][0]]),
        (west(s, x1), [OAK_WAY[0][1], z1]),
    ];
    for (side, u) in sides {
        panels(s, side, u, y, wood);
    }
    // Pilasters between the panels.
    for k in 0..5 {
        let z = z0 + 0.25 + (z1 - z0 - 0.5) * k as f32 / 4.;
        // The hearth has the middle one's place.
        if k != 2 {
            east(s, x0).rib(s, OAK, [z - 0.16, z + 0.16], y, 0.12);
        }
        let x = x0 + 0.25 + (x1 - x0 - 0.5) * k as f32 / 4.;
        north(s, z1).rib(s, OAK, [x - 0.16, x + 0.16], y, 0.12);
        south(s, z0).rib(s, OAK, [x - 0.16, x + 0.16], y, 0.12);
    }
    fireplace(s, east(s, x0), 9.3, FLOOR, TRIM);
    ceiling(s, &OAK_ROOM, [4, 5]);
    let rug = [v(-25.4, FLOOR + 0.03, 6.6), v(-21., FLOOR + 0.05, 12.4)];
    deco_box(&mut s.m, CRIMSON, rug[0], rug[1]);
    table(s, v(-23.2, FLOOR, 9.4), [1.3, 1.3], MAHOGANY);
    for (d, way) in [
        (v(0., 0., -1.7), [0., 1.]),
        (v(0., 0., 1.7), [0., -1.]),
        (v(1.7, 0., 0.), [-1., 0.]),
    ] {
        chair(s, v(-23.2, FLOOR, 9.4) + d, way, [OAK, GILT]);
    }
    let at = v(-23.4, 3.8, 9.3);
    ring_light(s, at, 0.6, CEILING);
    light(s, &OAK_ROOM, 0.8, at - Vec3::Y * 0.3, 6.);
    lamp(
        s,
        0.4,
        v(-20.6, 3.2, 5.7),
        3.,
        [-20.6, HALL_X[0], 4.7, 6.7],
        [FLOOR, 4.1],
    );
}
