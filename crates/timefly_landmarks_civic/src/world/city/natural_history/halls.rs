//! The halls on the main floor: the foyer behind the 77th Street doors, the shaft beside it, the
//! Northwest Coast Hall, and since 1936 the Akeley Hall of African Mammals.
use super::*;
use crate::parts::lathe_sides;

const PLASTER: Colour = [176, 162, 138];
const MARBLE_FLOOR: Colour = [128, 120, 112];
const COAST_WALL: Colour = [92, 92, 88];
const CEDAR: Colour = [136, 92, 60];
/// The Akeley Hall's black-green marble.
const SERPENTINE: Colour = [54, 66, 60];
const RED_PAINT: Colour = [150, 44, 36];
const WHITE_PAINT: Colour = [206, 198, 180];

/// The three doors under the 77th Street arcade: their middles, half their width, their head.
pub(super) const DOORS: [f32; 3] = [-6.2, -0.7, 4.8];
pub(super) const DOOR_HALF: f32 = 1.5;
pub(super) const DOOR_TOP: f32 = 8.4;

const FOYER: Hall = Hall {
    wing: [-27., 15.6, 57., 84.],
    hall: [-16., 14.6, 60., 82.8],
    y: [LEVEL, 11.],
    top: 24.,
    ways: [
        &[[-5., 3., 9.2]],
        &[[-7.7, -4.7, 8.4], [-2.2, 0.8, 8.4], [3.3, 6.3, 8.4]],
        &[],
        &[[66., 70., 9.]],
    ],
    foot: LEVEL,
    stone: GRANITE,
    lining: PLASTER,
    paving: MARBLE_FLOOR,
};

/// The hall that has shown the peoples of the Northwest Coast since 1899.
const COAST: Hall = Hall {
    wing: [-12., 10.4, 0., 57.],
    hall: [-11.2, 9.6, 0.8, 56.2],
    y: [LEVEL, 13.],
    top: EAVES,
    ways: [&[], &[[-5., 3., 9.2]], &[], &[]],
    foot: LEVEL,
    stone: COURT,
    lining: COAST_WALL,
    paving: [84, 72, 62],
};
const COAST_NORTH: &[[f32; 3]] = &[[-4., 1., 9.]];
const COAST_EAST: &[[f32; 3]] = &[[24., 29., 9.]];

/// From the Northwest Coast Hall to the balcony of Ocean Life.
const TO_OCEAN: Hall = Hall {
    wing: [10.4, 21., 22., 31.],
    hall: [10.4, 21., 24., 29.],
    y: [LEVEL, 9.],
    top: 10.,
    ways: [&[]; 4],
    foot: LEVEL,
    stone: COURT,
    lining: PLASTER,
    paving: MARBLE_FLOOR,
};

/// From the Northwest Coast Hall's north end round to the Akeley Hall.
const TO_AKELEY: [Hall; 2] = [
    Hall {
        wing: [-6., 22., -7., 0.],
        hall: [-5., 21., -6., -1.],
        y: [LEVEL, 9.],
        top: 12.,
        ways: [&[[16.6, 21., 9.]], &[[-4., 1., 9.]], &[], &[]],
        foot: LEVEL,
        stone: COURT,
        lining: PLASTER,
        paving: MARBLE_FLOOR,
    },
    Hall {
        wing: [16., 22., -34., -7.],
        hall: [16.6, 21., -23., -7.],
        y: [LEVEL, 9.],
        top: 12.,
        ways: [&[], &[], &[], &[[-22.5, -17.5, 9.]]],
        foot: LEVEL,
        stone: COURT,
        lining: PLASTER,
        paving: MARBLE_FLOOR,
    },
];

const AKELEY: Hall = Hall {
    wing: [22., 74., -34., -6.],
    hall: [23., 61., -33., -7.],
    y: [LEVEL, 15.4],
    top: EAVES,
    ways: [&[], &[], &[[-22.5, -17.5, 9.]], &[[-22.5, -17.5, 9.]]],
    foot: LEVEL,
    stone: COURT,
    lining: SERPENTINE,
    paving: [70, 74, 72],
};
/// The balcony of the Akeley Hall, and how deep it is.
const BALCONY: f32 = 10.2;
const BALCONY_DEEP: f32 = 3.6;

pub(super) fn draw(s: &mut Site, age: Age) {
    let m = &mut s.m;
    FOYER.build(m);
    let doors = DOORS.map(|x| [x - DOOR_HALF, x + DOOR_HALF, DOOR_TOP]);
    m.hang_doors(crate::doors::BRONZE, true, &doors, [83.4, -1.], LEVEL);
    for x in [-8., 7.] {
        m.light_in(
            Vec3::new(0.62, 0.5, 0.36),
            v(x, 9.8, 71.),
            10.,
            FOYER.room(),
        );
    }
    let mut coast = COAST;
    if age >= Age::Memorial {
        coast.ways[0] = COAST_NORTH;
        coast.ways[3] = COAST_EAST;
        for hall in TO_AKELEY.iter().chain([&TO_OCEAN]) {
            hall.build(m);
            let [x0, x1, z0, z1] = hall.hall;
            let at = v((x0 + x1) / 2., 8.4, (z0 + z1) / 2.);
            m.light_in(Vec3::new(0.5, 0.42, 0.32), at, 13., hall.room());
        }
    }
    coast.build(m);
    foyer(s);
    peoples(s);
    if age >= Age::Memorial {
        AKELEY.build(&mut s.m);
        akeley(s);
    }
}

/// Columns in the foyer, and one of the museum's meteorites on its stand.
fn foyer(s: &mut Site) {
    let n = s.steps(12, 6, 0);
    for x in [-10.6, 9.2] {
        for z in [65., 77.5] {
            crate::interiors::column(&mut s.m, PLASTER, v2(x, z), 0.42, [LEVEL, 11.], n);
        }
    }
    let at = v(-10.6, LEVEL, 71.5);
    solid_box(&mut s.m, BLACK, at - v(1.2, 0., 0.8), at + v(1.2, 0.7, 0.8));
    let rough = |t: f32, p: f32| {
        let (sin, cos) = (TAU * t).sin_cos();
        let r = 0.85 + 0.12 * (3. * TAU * t).sin() * (PI * p).sin();
        let ring = (PI * p).sin() * r;
        at + v(
            1.1 * ring * cos,
            1.35 - 0.7 * r * (PI * p).cos(),
            0.75 * ring * sin,
        )
    };
    let (rows, cols) = (s.steps(12, 6, 1), s.steps(6, 4, 1));
    s.shell([74, 62, 54], rows, cols, rough);
}

/// The Northwest Coast Hall: rows of columns, carved poles, cases, and the Great Canoe, 19 m of
/// red cedar, hung over the middle.
fn peoples(s: &mut Site) {
    let y = LEVEL;
    let room = COAST.room();
    for z in [7., 21., 35., 49.] {
        for x in [-6.6, 5.] {
            m_lamp(s, v(x, 10.4, z), room);
        }
    }
    for (k, z) in [7., 14., 21., 35., 42., 49.].into_iter().enumerate() {
        for (side, x) in [-7.4, 5.8].into_iter().enumerate() {
            pole(
                s,
                v2(x, z),
                y,
                6.2 + 0.5 * ((k * 5 + side * 3) % 4) as f32,
                k + side,
            );
        }
    }
    // Cases against both walls, clear of the ways through.
    for z in [4., 11., 18., 35., 42., 49.] {
        for x in [-10.6, 9.] {
            let (lo, hi) = (v(x - 0.6, y, z - 2.4), v(x + 0.6, y + 2.6, z + 2.4));
            solid_box(&mut s.m, WOOD, lo, hi);
            let face = if x < 0. { 1. } else { -1. };
            let front = Wall::new([x + 0.6 * face, z], [face, 0.], s.lod);
            let pane = Opening::new(0., 4.4, y + 0.7, y + 2.4, Head::Flat);
            front.pane(s.m.part([96, 90, 74]), pane, 0.03);
            if s.full() {
                case(s, front, z as usize);
            }
        }
    }
    canoe(s, v(-0.8, y + 4., 28.5));
}

fn m_lamp(s: &mut Site, at: Vec3, room: [Vec3; 2]) {
    s.m.light_in(Vec3::new(0.66, 0.56, 0.44), at, 10., room);
}

/// Masks and bowls behind the glass of a case.
fn case(s: &mut Site, front: Wall, seed: usize) {
    for k in 0..5 {
        let u = 0.85 * k as f32 - 1.7;
        let foot = LEVEL + 0.95 + 0.35 * ((k + seed) % 3) as f32;
        let c = [RED_PAINT, CEDAR, WHITE_PAINT, BLACK][(k + seed) % 4];
        let (w, h) = (0.22, 0.5);
        front.bar(s.m.part(c), [u - w, u + w], [foot, foot + h], [0.03, 0.2]);
        let eyes = if c == BLACK { WHITE_PAINT } else { BLACK };
        for e in [-0.1, 0.1] {
            let y = [foot + 0.28, foot + 0.35];
            front.bar(s.m.part(eyes), [u + e - 0.05, u + e + 0.05], y, [0.2, 0.22]);
        }
    }
}

/// A totem pole: figures one over another, each with a brow, eyes and a beak or a mouth.
fn pole(s: &mut Site, c: Vec2, y: f32, high: f32, seed: usize) {
    let n = s.steps(10, 6, 0);
    let r = 0.42;
    let b = s.m.round_part(CEDAR);
    let (foot, top) = (y + 0.25, y + high);
    let shaft = [(r, foot), (0.94 * r, top), (0., top + 0.02)];
    lathe_sides(b, c, &shaft, n, 0.);
    solid_box(
        &mut s.m,
        BLACK,
        point(c, y) - v(0.6, 0., 0.6),
        point(c, y + 0.25) + v(0.6, 0., 0.6),
    );
    s.m.collide(point(c, y + high / 2.), v(0.84, high, 0.84));
    if !s.full() {
        return;
    }
    let out = if c.x < 0. { 1. } else { -1. };
    let front = Wall::new([c.x + out * 0.8 * r, c.y], [out, 0.], s.lod);
    let figures = 4;
    let step = (top - foot) / figures as f32;
    for k in 0..figures {
        let y = foot + step * k as f32;
        let paint = [RED_PAINT, BLACK, WHITE_PAINT][(k + seed) % 3];
        let mut bar = |c: Colour, u: [f32; 2], v: [f32; 2], d: f32| {
            let v = [y + v[0] * step, y + v[1] * step];
            front.bar(s.m.part(c), u, v, [-0.1, d]);
        };
        bar(CEDAR, [-0.34, 0.34], [0.05, 0.16], 0.2);
        bar(paint, [-0.36, 0.36], [0.78, 0.84], 0.16);
        for side in [-1f32, 1.] {
            let u = |a: f32, b: f32| [(side * a).min(side * b), (side * a).max(side * b)];
            bar(WHITE_PAINT, u(0.06, 0.28), [0.62, 0.74], 0.12);
            bar(BLACK, u(0.12, 0.22), [0.65, 0.72], 0.14);
            bar(CEDAR, u(0.3, 0.44), [0.2, 0.46], 0.14);
        }
        if (k + seed).is_multiple_of(2) {
            bar(paint, [-0.07, 0.07], [0.5, 0.64], 0.62);
        } else {
            bar(RED_PAINT, [-0.24, 0.24], [0.48, 0.55], 0.16);
        }
    }
}

/// The Great Canoe, along `z`, `at` the middle of its keel.
fn canoe(s: &mut Site, at: Vec3) {
    const LONG: f32 = 19.2;
    let half = |t: f32| 1.2 * (1. - (2. * t - 1.).abs().powf(2.6)).max(0.).sqrt() + 0.02;
    let rim = |t: f32| 1.15 + 1.1 * (2. * t - 1.).abs().powi(4);
    let keel = |t: f32| 0.35 * (2. * t - 1.).abs().powi(6);
    let (rows, cols) = (s.steps(24, 12, 1), s.steps(8, 6, 1));
    let hull = |inset: f32| {
        move |t: f32, p: f32| {
            let a = PI * p;
            let deep = rim(t) - keel(t) - inset;
            at + v(
                (half(t) - inset * 0.8).max(0.01) * a.cos(),
                rim(t) - deep * a.sin(),
                LONG * (t - 0.5) * (1. - 0.02 * inset),
            )
        }
    };
    s.shell([70, 58, 50], rows, cols, hull(0.));
    // A red line under each rim, and pale ovals at both ends.
    for side in [0f32, 1.] {
        let on = |t: f32, p: f32| hull(-0.03)(t, side + (1. - 2. * side) * p);
        for i in 0..rows {
            let t = |i: usize| i as f32 / rows as f32;
            let (a, b) = (on(t(i), 0.07), on(t(i + 1), 0.07));
            crate::parts::wire(s.m.part(RED_PAINT), a, b, 0.05);
        }
        for t in [0.07, 0.12, 0.17, 0.83, 0.88, 0.93f32] {
            let quad = [
                on(t - 0.016, 0.16),
                on(t + 0.016, 0.16),
                on(t + 0.016, 0.3),
                on(t - 0.016, 0.3),
            ];
            let out = quad[0] - (at + Vec3::Y).with_z(quad[0].z);
            face(s.m.part(WHITE_PAINT), &quad, out);
        }
    }
    // Its inside, seen from over the rim.
    let b = s.m.part(CEDAR);
    let lining = hull(0.08);
    for i in 0..rows {
        for j in 0..cols {
            let f = |i: usize, j: usize| lining(i as f32 / rows as f32, j as f32 / cols as f32);
            let quad = [f(i, j), f(i + 1, j), f(i + 1, j + 1), f(i, j + 1)];
            face(b, &quad, at + Vec3::Y * 2. - (quad[0] + quad[2]) / 2.);
        }
    }
    for k in 0..5 {
        let z = at.z - 6. + 3. * k as f32;
        let y = at.y + 0.85;
        deco_box(
            &mut s.m,
            CEDAR,
            v(at.x - 1., y, z - 0.14),
            v(at.x + 1., y + 0.06, z + 0.14),
        );
    }
    for z in [-6., 6.] {
        for x in [-1.1, 1.1] {
            let foot = at + v(x, 1.1, z);
            crate::parts::wire(s.m.part(BLACK), foot, foot.with_y(13.), 0.025);
        }
    }
    s.m.collide(at + v(0., 0.7, 0.), v(2.4, 1.5, 14.));
    for z in [-8.2, 8.2] {
        s.m.collide(at + v(0., 1.2, z), v(1., 1.9, 2.6));
    }
}

/// The Akeley Hall: eight elephants in the middle and two floors of lit windows round them.
fn akeley(s: &mut Site) {
    let [x0, x1, z0, z1] = AKELEY.hall;
    let mid = v2((x0 + x1) / 2., (z0 + z1) / 2.);
    let (long, wide) = (x1 - x0, z1 - z0);
    balcony(s);
    for (floor, seed) in [(LEVEL, 0), (BALCONY, 3)] {
        let size = [4.4, 3., floor + 0.6];
        let lod = s.lod;
        let sides = [
            (Wall::new([mid.x, z0], [0., 1.], lod), long, 6, None),
            (Wall::new([mid.x, z1], [0., -1.], lod), long, 6, None),
        ];
        let way = (floor == LEVEL).then_some([0., 2.5]);
        let ends = [
            (Wall::new([x0, mid.y], [1., 0.], lod), wide - 3., 3, way),
            (Wall::new([x1, mid.y], [-1., 0.], lod), wide - 3., 3, way),
        ];
        for (k, (wall, len, n, way)) in sides.into_iter().chain(ends).enumerate() {
            beasts::row(s, wall, len, n, size, way, seed + 2 * k);
        }
    }
    // The herd on its low stand.
    let foot = LEVEL + 0.55;
    let stand = rect([31.5, 52.5, -24.6, -15.4]);
    s.block(BLACK, stand, LEVEL, foot);
    for (x, z, yaw, size, alarmed) in [
        (48.6, -20., 0.1, 1.06, true),
        (44.2, -22.2, 0.35, 0.94, false),
        (44.4, -17.7, -0.3, 0.96, false),
        (40.4, -20.1, 0.05, 0.9, false),
        (37.4, -22.6, 2.8, 0.86, false),
        (37.2, -17.6, -2.9, 0.88, false),
        (34.2, -20.2, PI, 1.02, true),
        (41., -22.9, 1., 0.55, false),
    ] {
        let at = Stand::new(v(x, foot, z), yaw, size);
        creatures::elephant(s, at, alarmed);
    }
    let room = AKELEY.room();
    let glow = Vec3::new(0.62, 0.52, 0.38);
    for x in [27., 42., 57.] {
        for z in [z0 + 4.2, z1 - 4.2] {
            s.m.light_in(glow, v(x, 8.9, z), 9., room);
        }
    }
    for x in [32., 52.] {
        s.m.light_in(glow, v(x, 14., -20.), 13., room);
    }
}

/// The gallery round the Akeley Hall.
fn balcony(s: &mut Site) {
    let [x0, x1, z0, z1] = AKELEY.hall;
    let d = BALCONY_DEEP;
    ledge(&mut s.m, [x0, x1, z0, z1], d, BALCONY, SERPENTINE);
    let n = s.steps(8, 5, 0);
    for k in 0..5 {
        let x = x0 + d + (x1 - x0 - 2. * d) * k as f32 / 4.;
        for z in [z0 + d - 0.3, z1 - d + 0.3] {
            let r = 0.34;
            crate::interiors::column(&mut s.m, SERPENTINE, v2(x, z), r, [LEVEL, BALCONY - 0.4], n);
        }
    }
}

/// A balcony `deep` round a room, with its parapet.
pub(super) fn ledge(m: &mut Model, room: [f32; 4], deep: f32, y: f32, c: Colour) {
    let [x0, x1, z0, z1] = room;
    let (a0, a1, b0, b1) = (x0 + deep, x1 - deep, z0 + deep, z1 - deep);
    for [x0, x1, z0, z1] in [
        [x0, x1, z0, b0],
        [x0, x1, b1, z1],
        [x0, a0, b0, b1],
        [a1, x1, b0, b1],
    ] {
        solid_box(m, c, v(x0, y - 0.4, z0), v(x1, y, z1));
    }
    let t = 0.2;
    for (lo, hi) in [
        (v2(a0 - t, b0 - t), v2(a1 + t, b0)),
        (v2(a0 - t, b1), v2(a1 + t, b1 + t)),
        (v2(a0 - t, b0), v2(a0, b1)),
        (v2(a1, b0), v2(a1 + t, b1)),
    ] {
        solid_box(m, c, point(lo, y), point(hi, y + 0.95));
        deco_box(
            m,
            BRONZE,
            point(lo - 0.04, y + 0.95),
            point(hi + 0.04, y + 1.05),
        );
    }
}
