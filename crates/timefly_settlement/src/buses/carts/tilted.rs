//! Wagons and carts under a hood of canvas or cloth.
use super::*;
use std::f32::consts::PI;

/// Cloth over hoops: each given how far along it stands (m), the half width and height of its
/// feet, and its top.
fn tilt(b: &mut Builder, hoops: &[[f32; 4]]) {
    const ROUND: usize = 10;
    let at = |[x, half, foot, top]: [f32; 4], k: usize| {
        let (s, c) = (PI * k as f32 / ROUND as f32).sin_cos();
        // Fuller than half a circle, as canvas over bent wood.
        Vec3::new(x, foot + (top - foot) * s.max(0.0).powf(0.7), half * c)
    };
    for pair in hoops.windows(2) {
        for k in 0..ROUND {
            let quad = [
                at(pair[0], k),
                at(pair[1], k),
                at(pair[1], k + 1),
                at(pair[0], k + 1),
            ];
            b.add(&quad, &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]]);
        }
    }
}

/// A hoop's own wood.
fn hoop(b: &mut Builder, [x, half, foot, top]: [f32; 4]) {
    const ROUND: usize = 8;
    let at = |k: usize| {
        let (s, c) = (PI * k as f32 / ROUND as f32).sin_cos();
        Vec3::new(x, foot + (top - foot) * s.max(0.0).powf(0.7), half * c)
    };
    for k in 0..ROUND {
        taper(b, at(k), at(k + 1), 0.022, 0.022);
    }
}

/// A box whose floor and sides rise toward both ends, so that its load doesn't slide out on the
/// hills, under a tilt that leans out beyond them.
pub(super) fn conestoga(shapes: &mut Shapes, plan: Plan) {
    const BLUE: [u8; 3] = [96, 134, 168];
    const RED: [u8; 3] = [176, 48, 36];
    let x = [plan.back - 1.08, plan.front + 0.72];
    let middle = (x[0] + x[1]) / 2.0;
    let rise = |x: f32| {
        let t = (x - middle) / (middle - plan.back + 1.08);
        0.24 * t * t
    };
    const PARTS: usize = 8;
    let post = |k: usize| x[0].lerp(x[1], k as f32 / PARTS as f32);
    for k in 0..PARTS {
        let (a, b) = (post(k), post(k + 1));
        for z in [-0.62f32, 0.62] {
            let lean = z.signum() * 0.12;
            let low = |x: f32| Vec3::new(x, 0.96 + rise(x), z);
            let high = |x: f32| Vec3::new(x, 1.66 + rise(x), z + lean);
            let sides = [low(a), low(b), high(b), high(a)];
            let both = [[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]];
            shapes.fixed(BLUE).add(&sides, &both);
            taper(shapes.fixed(BLUE), high(a), high(b), 0.035, 0.035);
            taper(shapes.fixed(BLUE), low(a), low(b), 0.045, 0.045);
            taper(shapes.fixed(BLACK), low(b), high(b), 0.02, 0.02);
        }
        let floor = [[a, -0.62], [b, -0.62], [b, 0.62], [a, 0.62]]
            .map(|[x, z]| Vec3::new(x, 0.96 + rise(x), z));
        shapes
            .fixed(TIMBER)
            .add(&floor, &[[0, 2, 1], [0, 3, 2], [0, 1, 2], [0, 2, 3]]);
    }
    for x in x {
        let y = 0.96 + rise(x);
        let tilt = Quat::from_rotation_z(if x > middle { -0.25 } else { 0.25 });
        shapes.fixed(BLUE).cuboid(
            Vec3::new(x, y + 0.36, 0.0),
            Vec3::new(0.05, 0.76, 1.32),
            tilt,
        );
    }
    let hoops = [
        [x[0] - 0.36, 0.62, 2.0, 3.3],
        [x[0] + 0.02, 0.77, 1.78, 3.02],
        [middle - 0.7, 0.77, 1.62, 2.8],
        [middle + 0.7, 0.77, 1.62, 2.8],
        [x[1] - 0.02, 0.77, 1.78, 3.02],
        [x[1] + 0.4, 0.62, 2.0, 3.3],
    ];
    tilt(shapes.fixed(CANVAS), &hoops);
    for at in hoops {
        hoop(shapes.fixed(OLD_TIMBER), at);
    }
    // The running gear, and the board that pulls out on the left for the driver to ride on.
    let red = shapes.fixed(RED);
    let ends = [plan.back, plan.front].map(|x| Vec3::new(x, 0.7, 0.0));
    taper(red, ends[0], ends[1], 0.055, 0.055);
    block(red, [plan.back, 0.86, 0.0], [0.2, 0.18, 1.4]);
    block(red, [plan.front, 0.78, 0.0], [0.24, 0.3, 1.3]);
    let [sx, sy, sz] = body(Cart::Conestoga).seat;
    let board = shapes.fixed(WOOD);
    span(
        board,
        [sx - 0.18, sy - 0.07, sz - 0.24],
        [sx + 0.22, sy - 0.02, -0.5],
    );
    // The box for the horses' feed, at the back.
    span(
        shapes.fixed(BLUE),
        [x[0] - 0.36, 1.22, -0.5],
        [x[0] - 0.06, 1.5, 0.5],
    );
}

pub(super) fn cape_wagon(shapes: &mut Shapes, plan: Plan) {
    const GREEN: [u8; 3] = [72, 104, 80];
    let x = [plan.back - 0.9, plan.front + 0.62];
    let paint = shapes.fixed(GREEN);
    bed(paint, x, 1.04, 0.66);
    boards(paint, x, [1.04, 1.52], 0.7, [true, false]);
    let wood = shapes.fixed(OLD_TIMBER);
    rails(wood, x, 1.54, 0.7);
    // The tilt covers the back of it, where the family slept.
    let from = plan.front - 0.42;
    let hoops = [
        [x[0], 0.84, 1.5, 2.8],
        [(x[0] + from) / 2.0, 0.86, 1.5, 2.85],
        [from, 0.84, 1.5, 2.8],
    ];
    tilt(shapes.fixed(CANVAS), &hoops);
    for at in hoops {
        hoop(shapes.fixed(OLD_TIMBER), at);
    }
    // The chest that is the driver's seat, and one on each side.
    let [sx, sy, _] = body(Cart::CapeWagon).seat;
    let chest = shapes.fixed([150, 92, 52]);
    span(chest, [sx - 0.24, 1.04, -0.6], [sx + 0.2, sy - 0.01, 0.6]);
    for z in [-0.84, 0.68] {
        let middle = (plan.back + plan.front) / 2.0;
        span(
            chest,
            [middle - 0.4, 1.02, z],
            [middle + 0.4, 1.38, z + 0.16],
        );
    }
    // The long whip.
    let whip = shapes.fixed(STICK);
    let hand = Vec3::new(sx + 0.36, sy + 0.28, 0.1);
    taper(whip, hand, hand + Vec3::new(0.9, 0.72, 0.3), 0.016, 0.006);
    farm::perch(shapes, plan);
}

const STICK: [u8; 3] = [150, 120, 78];
const HOOD: [u8; 3] = [50, 74, 122];

pub(super) fn peking_cart(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 0.78, plan.back + 0.62];
    let wood = shapes.fixed([112, 68, 42]);
    span(
        wood,
        [plan.back - 1.08, 0.86, -0.56],
        [plan.back + 0.98, 0.96, 0.56],
    );
    boards(wood, x, [0.96, 1.3], 0.56, [true, false]);
    let cloth = shapes.fixed(HOOD);
    let hoops = [
        [x[0] - 0.02, 0.6, 1.1, 2.06],
        [(x[0] + x[1]) / 2.0, 0.61, 1.1, 2.12],
        [x[1] + 0.02, 0.6, 1.1, 2.08],
    ];
    tilt(cloth, &hoops);
    // Its back is closed, and a curtain hangs before it.
    for (x, high) in [(x[0] - 0.012, 1.02), (x[1] - 0.02, 0.98)] {
        let face = [
            [-0.58, 0.0],
            [0.58, 0.0],
            [0.5, 0.72],
            [0.0, 1.0],
            [-0.5, 0.72],
        ];
        let points = face.map(|[z, y]| Vec3::new(x, 1.08 + y * high, z));
        let both = [
            [0, 1, 2],
            [0, 2, 3],
            [0, 3, 4],
            [0, 2, 1],
            [0, 3, 2],
            [0, 4, 3],
        ];
        cloth.add(&points, &both);
    }
    // A small window in each side, and black velvet along the hood's edges.
    for z in [-0.612, 0.612] {
        block(
            shapes.fixed(GLASS),
            [plan.back - 0.1, 1.36, z],
            [0.34, 0.26, 0.02],
        );
    }
    for at in hoops {
        hoop(
            shapes.fixed(BLACK),
            [at[0], at[1] + 0.012, at[2], at[3] + 0.012],
        );
    }
    // Iron studs all round the tyres would turn with them; the axle's caps stay.
    let brass = shapes.fixed(LAMP);
    for z in [-0.92, 0.88] {
        block(brass, [plan.back, 0.66, z + 0.02], [0.1, 0.1, 0.05]);
    }
}

pub(super) fn araba(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 1.28, plan.back + 1.2];
    let wood = shapes.fixed(TIMBER);
    bed(wood, x, 1.02, 0.7);
    let trim = shapes.of(Paint::Trim);
    boards(
        trim,
        [x[0], plan.back + 0.72],
        [1.02, 1.4],
        0.74,
        [true, false],
    );
    let wood = shapes.fixed(OLD_TIMBER);
    stakes(
        wood,
        [x[0], plan.back + 0.72],
        [0.96, 1.44],
        [0.77, 0.77],
        6,
    );
    rails(wood, [x[0], plan.back + 0.72], 1.44, 0.76);
    let hoops = [
        [x[0] + 0.02, 0.76, 1.42, 2.3],
        [plan.back - 0.3, 0.77, 1.42, 2.36],
        [plan.back + 0.7, 0.76, 1.42, 2.3],
    ];
    tilt(shapes.of(Paint::Livery), &hoops);
    // Gold along its edges, and cushions within.
    for at in [hoops[0], hoops[2]] {
        hoop(shapes.of(Paint::Trim), at);
    }
    let cushion = shapes.fixed([184, 120, 58]);
    span(
        cushion,
        [x[0] + 0.1, 1.02, -0.66],
        [plan.back + 0.6, 1.16, 0.66],
    );
}
