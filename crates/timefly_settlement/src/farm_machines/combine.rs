//! Combine harvesters of three periods, and a small one on tracks for rice. Each has a header
//! for grain with a reel on it, or one with a row of snouts for corn.
use super::*;
use timefly_core::landuse::crops::Crop;
use timefly_core::settlement::farm_work::{Combine, rounds::Reach};

const COMBINE_PAINTS: [Paint; 4] = [
    Paint {
        body: [46, 104, 48],
        rims: [238, 198, 34],
    },
    Paint {
        body: [176, 32, 30],
        rims: [206, 206, 200],
    },
    Paint {
        body: [228, 184, 40],
        rims: [176, 40, 36],
    },
    Paint {
        body: [164, 182, 62],
        rims: [196, 44, 36],
    },
];

/// The crops that take a header of their own; the first is the grain's.
pub const HEADERS: [Crop; 2] = [Crop::Wheat, Crop::Corn];

/// The size of a kind's parts (m).
struct Shape {
    header: f32,
    /// How far ahead of the front axle the knife is.
    knife: f32,
    front: Wheel,
    rear: Wheel,
    /// How far behind the front axle the rear one is.
    base: f32,
    /// Half the body's width, and its height.
    half: f32,
    top: f32,
}

impl Shape {
    fn of(kind: Combine) -> Shape {
        let wheel = |radius, width, track, lugs| Wheel {
            radius,
            width,
            track,
            lugs,
        };
        match kind {
            Combine::Open => Shape {
                header: 3.7,
                knife: 2.3,
                front: wheel(0.64, 0.4, 1.02, true),
                rear: wheel(0.36, 0.2, 0.75, false),
                base: 2.9,
                half: 0.72,
                top: 2.35,
            },
            Combine::Cab => Shape {
                header: 5.0,
                knife: 2.9,
                front: wheel(0.82, 0.6, 1.25, true),
                rear: wheel(0.46, 0.32, 1.0, true),
                base: 3.4,
                half: 0.86,
                top: 2.95,
            },
            Combine::Large => Shape {
                header: 7.6,
                knife: 3.5,
                front: wheel(1.0, 0.8, 1.5, true),
                rear: wheel(0.68, 0.5, 1.4, true),
                base: 3.8,
                half: 1.05,
                top: 3.45,
            },
            Combine::Paddy => Shape {
                header: 2.0,
                knife: 1.7,
                front: wheel(0.3, 0.4, 0.55, false),
                rear: wheel(0.3, 0.4, 0.55, false),
                base: 1.3,
                half: 0.75,
                top: 1.9,
            },
        }
    }
}

/// The room a combine of this `kind` takes to cut its field.
pub fn combine_reach(kind: Combine) -> Reach {
    let shape = Shape::of(kind);
    let (radius, around) = match kind {
        Combine::Open => (3.6, 3.4),
        Combine::Cab => (4.4, 4.2),
        Combine::Large => (5.4, 5.0),
        Combine::Paddy => (1.6, 2.4),
    };
    Reach {
        width: f64::from(shape.header) - 0.25,
        radius,
        around,
    }
}

/// How far (m) ahead of its origin a combine of this `kind` cuts.
pub fn knife_m(kind: Combine) -> f64 {
    f64::from(Shape::of(kind).knife)
}

/// Where its straw falls out: how far (m) behind the origin.
pub fn tail_m(kind: Combine) -> f64 {
    f64::from(Shape::of(kind).base) + 1.2
}

/// A combine of this `kind`, painted by a roll in [0, 1), with the header for `crop`; one in the
/// open has a `driver`.
pub fn combine(kind: Combine, crop: Crop, roll: f32, driver: Driver) -> Model {
    let n = COMBINE_PAINTS.len();
    let paint = COMBINE_PAINTS[(roll * n as f32) as usize % n];
    let shape = Shape::of(kind);
    let mut parts = Parts::default();
    let driver = match kind {
        Combine::Open => Some(open(&mut parts, paint, &shape, driver)),
        Combine::Cab => {
            cab(&mut parts, paint, &shape);
            None
        }
        Combine::Large => {
            large(&mut parts, paint, &shape);
            None
        }
        Combine::Paddy => Some(paddy(&mut parts, paint, &shape, driver)),
    };
    let mut tool = Parts::default();
    let reel = if crop == Crop::Corn {
        snouts(&mut tool, paint, &shape);
        None
    } else {
        Some(grain_header(&mut tool, paint, &shape))
    };
    throat(&mut tool, paint, &shape);
    let wheels = if kind == Combine::Paddy {
        Vec::new()
    } else {
        [(shape.front, 0.), (shape.rear, -shape.base)]
            .map(|(wheel, x)| {
                let (y, z) = (wheel.radius, wheel.track);
                parts.bar(IRON, [x, y, -z], [x, y, z], 0.09);
                Spinning {
                    mesh: wheel.pair(paint.rims),
                    at: Vec3::new(x, wheel.radius, 0.),
                    radius: wheel.radius,
                }
            })
            .into()
    };
    let (middle, half) = parts.bounds_with(driver.as_ref());
    let (tool_middle, tool_half) = tool.bounds();
    let mut solid = vec![(middle, half), (tool_middle, tool_half)];
    for (wheel, x) in [(shape.front, 0.), (shape.rear, -shape.base)] {
        let half = Vec3::new(wheel.radius, wheel.radius, wheel.width / 2.) * 0.92;
        for side in [-1., 1.] {
            solid.push((Vec3::new(x, wheel.radius, side * wheel.track), half));
        }
    }
    Model {
        body: parts.mesh(),
        driver,
        tool: tool.mesh(),
        lift: if kind == Combine::Paddy { 0.25 } else { 0.5 },
        wheels,
        reel,
        solid,
        base: -shape.base,
        track: shape.front.track,
        length: tool_middle.x + tool_half.x - (middle.x - half.x),
    }
}

/// The chute that carries the crop up from the header.
fn throat(tool: &mut Parts, paint: Paint, shape: &Shape) {
    let low = Vec3::new(shape.knife - 0.75, 0.5, 0.);
    let high = Vec3::new(0.45, shape.front.radius + 0.75, 0.);
    let way = high - low;
    let turn = Quat::from_rotation_z(way.y.atan2(way.x));
    let size = Vec3::new(way.length() + 0.2, 0.55, shape.half * 1.05);
    tool.of(paint.body).cuboid((low + high) / 2., size, turn);
}

/// The floor and the back of a header, with a point at either end that parts the crop.
fn pan(tool: &mut Parts, paint: Paint, shape: &Shape) {
    let (x, width) = (shape.knife, shape.header);
    tool.block(paint.body, [x - 0.8, 0.55, 0.], [0.08, 0.8, width]);
    tool.block(IRON, [x - 0.4, 0.17, 0.], [0.8, 0.06, width]);
    for side in [-1., 1.0f32] {
        let mut end = Builder::default();
        loft(
            &mut end,
            &[
                [x + 0.65, 0.1, 0.2, 0.03],
                [x - 0.1, 0.1, 0.75, 0.07],
                [x - 0.85, 0.12, 0.95, 0.07],
            ],
            0.02,
        );
        let at = Vec3::Z * side * width / 2.;
        tool.of(paint.body).append_shifted(&end, at);
    }
}

/// A header with a knife, a screw that draws the crop in, and a reel over them.
fn grain_header(tool: &mut Parts, paint: Paint, shape: &Shape) -> Spinning {
    pan(tool, paint, shape);
    let (x, half) = (shape.knife, shape.header / 2.);
    for k in 0..(shape.header / 0.15) as usize {
        let z = (k as f32 + 0.5) * 0.15 - half;
        taper(
            tool.of(STEEL),
            Vec3::new(x, 0.15, z),
            Vec3::new(x + 0.14, 0.13, z),
            0.03,
            0.006,
        );
    }
    let screw = [x - 0.5, 0.42];
    tool.bar(
        STEEL,
        [screw[0], screw[1], -half + 0.06],
        [screw[0], screw[1], half - 0.06],
        0.13,
    );
    // Its flights lead to the middle from both ends.
    let n = (half / 0.09) as usize;
    let flight = |k: usize, turn: f32| {
        let (s, c) = (turn + k as f32 * 0.9).sin_cos();
        Vec3::new(screw[0] + 0.25 * c, screw[1] + 0.25 * s, 0.)
    };
    for side in [-1., 1.0f32] {
        for k in 0..n {
            let z = |k: usize| Vec3::Z * side * (half - 0.08 - k as f32 * (half - 0.4) / n as f32);
            let inner = Vec3::new(screw[0], screw[1], 0.);
            let (a, b) = (flight(k, 0.) + z(k), flight(k + 1, 0.) + z(k + 1));
            let (c, d) = (inner + z(k), inner + z(k + 1));
            tool.of(STEEL)
                .add(&[a, b, c, d], &[[0, 1, 2], [1, 3, 2], [0, 2, 1], [1, 2, 3]]);
        }
    }
    let small = shape.header < 2.5;
    let round = if small { 0.38 } else { 0.52 };
    let at = Vec3::new(x + 0.12, 0.28 + round + 0.12, 0.);
    let mut reel = Parts::default();
    let long = half - 0.14;
    reel.bar(IRON, [0., 0., -long], [0., 0., long], 0.06);
    let mut bat = Parts::default();
    bat.block(paint.rims, [0., 0., 0.], [0.03, 0.05, long * 2.]);
    let mut tines = Builder::default();
    for k in 0..(long * 2. / 0.16) as usize {
        let z = (k as f32 + 0.5) * 0.16 - long;
        block(&mut tines, [0., -0.12, z], [0.012, 0.2, 0.012]);
    }
    const BATS: usize = 6;
    let stars = if small { 2 } else { 4 };
    for k in 0..BATS {
        let angle = TAU * k as f32 / BATS as f32;
        turned(reel.of(paint.rims), &bat.0[0].1, angle, round);
        // They point at the axle's far side from the bat, so they comb the crop as they pass.
        let mut comb = Builder::default();
        let turn = Quat::from_rotation_z(angle);
        comb.append_with(&tines, |p| turn * Vec3::new(-p.y, p.x, p.z));
        turned(reel.of(IRON), &comb, angle, round);
        for star in 0..stars {
            let z = (star as f32 / (stars - 1) as f32 * 2. - 1.) * (long - 0.05);
            let out = turn * Vec3::X * round;
            reel.bar(IRON, [0., 0., z], [out.x, out.y, z], 0.018);
        }
    }
    // The arms that hold it.
    for side in [-1., 1.0f32] {
        let z = side * (half - 0.05);
        tool.bar(paint.body, [x - 0.8, 0.95, z], [at.x, at.y, z], 0.035);
    }
    Spinning {
        mesh: reel.mesh(),
        at,
        radius: round * 0.8,
    }
}

/// A corn header: a snout between every two rows.
fn snouts(tool: &mut Parts, paint: Paint, shape: &Shape) {
    let (x, width) = (shape.knife, shape.header);
    tool.block(paint.body, [x - 0.8, 0.6, 0.], [0.1, 0.8, width]);
    tool.block(IRON, [x - 0.45, 0.28, 0.], [0.7, 0.16, width]);
    let rows = (width / 0.76) as usize;
    for k in 0..=rows {
        let z = (k as f32 / rows as f32 - 0.5) * width;
        let mut snout = Builder::default();
        loft(
            &mut snout,
            &[
                [x + 0.95, 0.1, 0.17, 0.035],
                [x + 0.3, 0.12, 0.42, 0.15],
                [x - 0.3, 0.2, 0.72, 0.21],
                [x - 0.78, 0.2, 0.86, 0.2],
            ],
            0.03,
        );
        tool.of(paint.body).append_shifted(&snout, Vec3::Z * z);
    }
}

/// The pipe that empties the tank, folded back along the left side.
fn spout(parts: &mut Parts, colour: Colour, shape: &Shape, long: f32) {
    let (y, z) = (shape.top - 0.1, -shape.half - 0.2);
    parts.bar(colour, [-0.3, y - 0.7, z], [-0.3, y, z], 0.14);
    parts.bar(colour, [-0.3, y, z], [-0.3 - long, y + 0.12, z], 0.14);
    parts.bar(
        BLACK,
        [-0.3 - long, y + 0.12, z],
        [-0.5 - long, y - 0.15, z],
        0.13,
    );
}

/// A machine of the first decades: belts and pulleys on its sides, the driver up in front in the
/// sun and the dust.
fn open(parts: &mut Parts, paint: Paint, shape: &Shape, driver: Driver) -> Figure {
    let (half, top) = (shape.half, shape.top);
    parts.body(
        paint.body,
        &[
            [0.75, 0.95, 1.75, half],
            [-2.3, 0.95, 1.95, half],
            [-3.2, 1.0, 1.9, half],
            [-4.0, 0.95, 1.5, half * 0.95],
        ],
        0.05,
    );
    // The tank, and the engine behind it.
    parts.body(
        paint.body,
        &[
            [-0.35, 1.8, top, half + 0.08],
            [-1.75, 1.8, top, half + 0.08],
        ],
        0.05,
    );
    parts.block(
        [196, 160, 84],
        [-1.05, top + 0.005, 0.],
        [1.2, 0.03, half * 1.9],
    );
    parts.block(IRON, [-2.35, 2.12, 0.1], [0.9, 0.5, 0.6]);
    stack(parts, -2.2, 0.2, 2.3, 2.95);
    spout(parts, paint.body, shape, 1.9);
    for side in [-1., 1.0f32] {
        let z = side * (half + 0.05);
        for (x, y, r) in [
            (-0.6, 1.35, 0.3),
            (-1.7, 1.55, 0.2),
            (-2.6, 1.3, 0.26),
            (-3.4, 1.4, 0.14),
        ] {
            let hub = Vec3::new(x, y, z);
            taper(
                parts.of(paint.rims),
                hub - Vec3::Z * 0.03,
                hub + Vec3::Z * 0.03,
                r,
                r,
            );
        }
        parts.bar(BLACK, [-0.6, 1.65, z], [-1.7, 1.75, z], 0.02);
        parts.bar(BLACK, [-0.6, 1.05, z], [-2.6, 1.04, z], 0.02);
        parts.bar(BLACK, [-1.7, 1.75, z], [-3.4, 1.54, z], 0.02);
        parts.block(TAIL, [-4.02, 1.2, side * 0.5], [0.04, 0.08, 0.1]);
    }
    // The platform with its rail, the seat and the wheel.
    let floor = 1.78;
    parts.block(IRON, [0.55, floor, 0.], [1.7, 0.05, 1.5]);
    for (x, z) in [(1.36, -0.72), (1.36, 0.72), (-0.2, 0.72)] {
        parts.bar(paint.body, [x, floor, z], [x, floor + 0.85, z], 0.02);
    }
    for y in [0.45, 0.85] {
        parts.bar(
            paint.body,
            [1.36, floor + y, -0.72],
            [1.36, floor + y, 0.72],
            0.02,
        );
        parts.bar(
            paint.body,
            [1.36, floor + y, 0.72],
            [-0.2, floor + y, 0.72],
            0.02,
        );
    }
    let hips = Vec3::new(0.2, floor + 0.62, 0.);
    parts.block(BLACK, [0.18, floor + 0.5, 0.], [0.4, 0.06, 0.44]);
    parts.bar(IRON, [0.18, floor, 0.], [0.18, floor + 0.5, 0.], 0.04);
    let wheel = Vec3::new(0.7, floor + 0.92, 0.);
    steering(parts, Vec3::new(0.98, floor, 0.), wheel);
    ladder(parts, 0.9, -0.86, floor);
    driver.seated(hips, wheel)
}

/// The steps up to a platform or a cab on the left side.
fn ladder(parts: &mut Parts, x: f32, z: f32, floor: f32) {
    for dx in [-0.2, 0.2] {
        parts.bar(
            IRON,
            [x + dx, 0.45, z - 0.12],
            [x + dx, floor + 0.7, z],
            0.018,
        );
    }
    for k in 0..((floor - 0.4) / 0.3) as usize {
        let y = 0.5 + 0.3 * k as f32;
        parts.block(IRON, [x, y, z - 0.1], [0.4, 0.03, 0.16]);
    }
}

/// A boxy machine of the 1970s and 1980s, its cab over the throat.
fn cab(parts: &mut Parts, paint: Paint, shape: &Shape) {
    let (half, top) = (shape.half, shape.top);
    parts.body(
        paint.body,
        &[
            [0.6, 1.15, 2.1, half],
            [-0.4, 1.0, 2.25, half],
            [-3.4, 1.0, 2.35, half],
            [-4.1, 1.05, 2.1, half],
            [-4.75, 0.95, 1.55, half * 0.9],
        ],
        0.05,
    );
    parts.body(
        paint.body,
        &[[0., 2.2, top, half + 0.24], [-1.9, 2.2, top, half + 0.24]],
        0.08,
    );
    parts.block(
        [196, 160, 84],
        [-0.95, top + 0.005, 0.],
        [1.6, 0.03, half * 2.],
    );
    parts.block(paint.body, [-2.7, 2.5, 0.], [1.3, 0.45, half * 1.7]);
    parts.block(BLACK, [-2.7, 2.5, half * 0.86], [0.9, 0.34, 0.03]);
    stack(parts, -2.3, -0.4, 2.7, 3.3);
    spout(parts, paint.body, shape, 3.2);
    for side in [-1., 1.0f32] {
        let z = side * (half + 0.012);
        parts.block(BLACK, [-2.4, 1.32, z], [2.1, 0.36, 0.03]);
        parts.block(paint.rims, [-2.2, 1.95, z], [2.6, 0.1, 0.025]);
        parts.block(TAIL, [-4.6, 1.5, side * 0.6], [0.06, 0.1, 0.16]);
    }
    let floor = 1.95;
    parts.block(BLACK, [0.85, floor, 0.], [1.5, 0.08, 1.7]);
    parts.body(
        GLASS,
        &[[1.52, floor, 3.3, 0.7], [0.2, floor, 3.34, 0.72]],
        0.04,
    );
    for x in [1.5, 0.55] {
        parts.pair(paint.body, [x, 2.66, 0.72], [0.08, 1.4, 0.05]);
    }
    let roof: &[_] = &[
        [1.72, 3.32, 3.42, 0.76],
        [1.45, 3.3, 3.52, 0.8],
        [0.1, 3.3, 3.52, 0.8],
    ];
    parts.body([228, 226, 216], roof, 0.05);
    for z in [-0.5, -0.2, 0.2, 0.5] {
        parts.block(LAMP, [1.7, 3.38, z], [0.06, 0.1, 0.16]);
    }
    parts.bar(BEACON, [0.3, 3.5, -0.5], [0.3, 3.66, -0.5], 0.06);
    ladder(parts, 0.75, -1.0, floor);
}

/// A machine of today, rounded and as big as a small house.
fn large(parts: &mut Parts, paint: Paint, shape: &Shape) {
    let (half, top) = (shape.half, shape.top);
    let wide = half + 0.3;
    parts.body(
        paint.body,
        &[
            [0.75, 1.5, 2.4, half],
            [-0.6, 1.35, 2.7, wide],
            [-2.2, 1.25, 2.95, wide],
            [-3.9, 1.3, 2.95, wide],
            [-4.8, 1.4, 2.6, wide * 0.94],
            [-5.3, 1.45, 2.1, wide * 0.86],
        ],
        0.18,
    );
    parts.block(IRON, [-2., 1.2, 0.], [4.6, 0.5, half * 1.5]);
    // The tank's flaps stand open, grain between them.
    let mut flaps = Builder::default();
    let (low, high) = ([-0.35, -2.35, 1.05], [-0.1, -2.7, 1.45]);
    let ring = |[front, back, z]: [f32; 3], y| {
        [(front, z), (front, -z), (back, -z), (back, z)].map(|(x, z)| Vec3::new(x, y, z))
    };
    let (a, b) = (ring(low, 2.8), ring(high, top + 0.2));
    for k in 0..4 {
        let j = (k + 1) % 4;
        let corners = [a[k], a[j], b[j], b[k]];
        flaps.add(&corners, &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]]);
    }
    parts.of(BLACK).append_shifted(&flaps, Vec3::ZERO);
    parts.block([196, 160, 84], [-1.36, top - 0.12, 0.], [2.2, 0.2, 2.35]);
    spout(parts, paint.body, shape, 4.6);
    for side in [-1., 1.0f32] {
        let z = side * (wide + 0.012);
        parts.block(BLACK, [-3.3, 2.0, z], [1.7, 0.6, 0.03]);
        parts.block(
            paint.rims,
            [-2.0, 2.62, side * (wide - 0.02)],
            [2.8, 0.1, 0.05],
        );
        parts.block(TAIL, [-5.2, 1.9, side * 0.9], [0.1, 0.12, 0.3]);
    }
    let floor = 2.05;
    parts.block(BLACK, [1.1, floor, 0.], [1.7, 0.1, 2.0]);
    parts.body(
        GLASS,
        &[
            [2.1, floor + 0.15, 3.6, 0.62],
            [1.9, floor, 3.68, 0.86],
            [0.55, floor, 3.7, 0.9],
            [0.4, floor, 3.7, 0.86],
        ],
        0.06,
    );
    parts.pair(BLACK, [0.95, 2.85, 0.9], [0.09, 1.65, 0.04]);
    parts.body(
        paint.body,
        &[
            [2.4, 3.68, 3.78, 0.72],
            [2.0, 3.66, 3.92, 0.95],
            [0.35, 3.66, 3.95, 0.98],
            [0.1, 3.68, 3.86, 0.9],
        ],
        0.07,
    );
    for z in [-0.6, -0.36, -0.12, 0.12, 0.36, 0.6] {
        parts.block(LAMP, [2.36, 3.72, z], [0.08, 0.08, 0.16]);
    }
    parts.pair(BLACK, [2.1, 3.1, 1.35], [0.08, 0.5, 0.24]);
    parts.pair(BLACK, [2.1, 3.42, 1.12], [0.04, 0.04, 0.5]);
    parts.pair(BEACON, [0.3, 3.98, 0.8], [0.12, 0.14, 0.12]);
    ladder(parts, 1.1, -1.25, floor);
}

/// A rice combine: a box on a pair of rubber tracks, narrow enough for a small paddy.
fn paddy(parts: &mut Parts, paint: Paint, shape: &Shape, driver: Driver) -> Figure {
    for side in [-1., 1.0f32] {
        track(parts, 0.45, -1.5, side * shape.front.track);
    }
    let (half, top) = (shape.half, shape.top);
    parts.block(IRON, [-0.5, 0.62, 0.], [2.2, 0.14, 1.3]);
    parts.body(
        paint.body,
        &[
            [0.55, 0.7, 1.5, half],
            [-0.2, 0.7, top, half],
            [-1.7, 0.7, top, half],
            [-2.1, 0.8, 1.5, half * 0.94],
        ],
        0.07,
    );
    parts.pair(BLACK, [-0.95, 1.1, half], [1.1, 0.42, 0.03]);
    parts.pair(TAIL, [-2.08, 1.35, 0.5], [0.05, 0.08, 0.14]);
    spout(parts, [222, 222, 214], shape, 1.6);
    // The seat is at the front on the right.
    let floor = 0.98;
    parts.block(BLACK, [0.85, floor, 0.35], [0.8, 0.05, 0.75]);
    let hips = Vec3::new(0.5, 1.62, 0.35);
    parts.block(BLACK, [0.5, 1.52, 0.35], [0.42, 0.06, 0.44]);
    let wheel = Vec3::new(1.0, 1.85, 0.35);
    parts.block(paint.body, [1.14, 1.35, 0.35], [0.14, 0.75, 0.6]);
    steering(parts, Vec3::new(1.14, 1.6, 0.35), wheel);
    driver.seated(hips, wheel)
}

/// One rubber track about its rollers, between `front` and `back`.
fn track(parts: &mut Parts, front: f32, back: f32, z: f32) {
    const RADIUS: f32 = 0.27;
    const WIDE: f32 = 0.36;
    let end = |x: f32| Vec3::new(x, RADIUS + 0.02, z);
    let half = Vec3::Z * WIDE / 2.;
    let b = parts.of(BLACK);
    for x in [front, back] {
        taper(b, end(x) - half, end(x) + half, RADIUS, RADIUS);
    }
    let middle = (front + back) / 2.;
    block(
        b,
        [middle, RADIUS + 0.02, z],
        [front - back, RADIUS * 1.94, WIDE],
    );
    for k in 0..12 {
        let x = back + (k as f32 + 0.5) * (front - back) / 12.;
        block(b, [x, 0.02, z], [0.06, 0.05, WIDE + 0.02]);
    }
    for k in 0..4 {
        let x = back + 0.2 + k as f32 * (front - back - 0.4) / 3.;
        let hub = Vec3::new(x, 0.2, z);
        let out = half + Vec3::Z * 0.015;
        taper(parts.of(IRON), hub - out, hub + out, 0.12, 0.12);
    }
}

/// The exhaust, straight up.
fn stack(parts: &mut Parts, x: f32, z: f32, low: f32, high: f32) {
    parts.bar(IRON, [x, low, z], [x, high, z], 0.045);
}
