//! Open carts and wagons for goods, with something on them.
use super::*;
use timefly_geom::{oval, profile};

const HAY: [u8; 3] = [198, 170, 92];
const STRAW: [u8; 3] = [206, 184, 122];
const BARREL: [u8; 3] = [130, 88, 50];
const MELON: [u8; 3] = [82, 118, 58];

/// Full sacks, each given its middle.
fn sacks(shapes: &mut Shapes, at: &[[f32; 3]]) {
    let b = shapes.fixed(SACKING);
    for &p in at {
        oval(b, p.into(), Vec3::new(0.34, 0.17, 0.24));
    }
}

/// The driver's board across the bed.
fn seat(shapes: &mut Shapes, at: [f32; 3], wide: f32) {
    let wood = shapes.fixed(WOOD);
    block(wood, [at[0], at[1] - 0.03, at[2]], [0.36, 0.05, wide]);
}

pub(super) fn cart(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 1.1, plan.back + 1.1];
    let paint = shapes.of(Paint::Livery);
    bed(paint, x, 0.92, 0.62);
    boards(paint, x, [0.92, 1.38], 0.66, [true, true]);
    let trim = shapes.of(Paint::Trim);
    rails(trim, x, 1.4, 0.65);
    stakes(trim, x, [0.86, 1.4], [0.68, 0.68], 4);
    let at = |x, y, z| [plan.back + x, y, z];
    sacks(
        shapes,
        &[
            at(-0.65, 1.2, -0.3),
            at(-0.62, 1.2, 0.3),
            at(0.12, 1.2, -0.28),
            at(0.1, 1.2, 0.3),
            at(-0.3, 1.5, 0.0),
        ],
    );
    seat(shapes, body(Cart::FarmCart).seat, 1.36);
}

pub(super) fn wagon(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 0.8, plan.front + 0.5];
    let paint = shapes.of(Paint::Livery);
    bed(paint, x, 1.0, 0.6);
    boards(paint, x, [1.0, 1.2], 0.64, [true, true]);
    // Sides like ladders, leaning out over the wheels.
    let wood = shapes.fixed(TIMBER);
    stakes(wood, x, [1.0, 1.7], [0.62, 0.94], 9);
    rails(wood, x, 1.42, 0.82);
    rails(wood, x, 1.7, 0.95);
    let hay = shapes.fixed(HAY);
    let to = plan.front + 0.02;
    let load = [
        [x[0] + 0.06, 1.55, 0.3, 0.5],
        [x[0] + 0.4, 1.58, 0.62, 0.78],
        [(x[0] + to) / 2.0, 1.58, 0.72, 0.82],
        [to - 0.35, 1.56, 0.6, 0.78],
        [to, 1.5, 0.28, 0.5],
    ];
    profile(hay, &load, 0.0);
    seat(shapes, body(Cart::FarmWagon).seat, 1.3);
    perch(shapes, plan);
}

/// The pole under a wagon that joins its axles.
pub(super) fn perch(shapes: &mut Shapes, plan: Plan) {
    let dark = shapes.fixed(OLD_TIMBER);
    let ends = [plan.back, plan.front].map(|x| Vec3::new(x, 0.62, 0.0));
    taper(dark, ends[0], ends[1], 0.05, 0.05);
    block(dark, [plan.front, 0.78, 0.0], [0.4, 0.3, 0.5]);
}

pub(super) fn dray(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 0.85, plan.front + 0.4];
    let paint = shapes.of(Paint::Livery);
    bed(paint, x, 0.98, 0.9);
    for z in [-0.88, 0.88] {
        span(paint, [x[0], 0.8, z - 0.03], [x[1], 0.98, z + 0.03]);
    }
    let wood = shapes.fixed(BLACK);
    stakes(
        wood,
        [x[0] + 0.05, x[1] - 0.6],
        [0.98, 1.36],
        [0.86, 0.86],
        5,
    );
    rails(wood, [x[0] + 0.05, x[1] - 0.6], 1.34, 0.86);
    let barrel = |shapes: &mut Shapes, x: f32, y: f32, z: f32| {
        let rings = [
            [x - 0.4, y, 0.2, 0.2],
            [x - 0.2, y, 0.25, 0.25],
            [x + 0.2, y, 0.25, 0.25],
            [x + 0.4, y, 0.2, 0.2],
        ];
        profile(shapes.fixed(BARREL), &rings, z);
        let hoops = shapes.fixed(BLACK);
        for (off, r) in [(-0.3, 0.238), (0.3, 0.238), (0.0, 0.262)] {
            let at = Vec3::new(x + off, y, z);
            taper(hoops, at - Vec3::X * 0.02, at + Vec3::X * 0.02, r, r);
        }
    };
    let row = |k: usize| x[0] + 0.5 + 0.86 * k as f32;
    for k in 0..3 {
        for z in [-0.54, 0.0, 0.54] {
            barrel(shapes, row(k), 1.24, z);
        }
        for z in [-0.27, 0.27] {
            barrel(shapes, row(k), 1.62, z);
        }
    }
    // The driver's seat, high on its irons over the front wheels.
    let at = body(Cart::Dray).seat;
    seat(shapes, at, 1.2);
    let irons = shapes.fixed(BLACK);
    for z in [-0.5, 0.5] {
        taper(
            irons,
            Vec3::new(at[0], 0.98, z),
            Vec3::new(at[0], at[1] - 0.05, z),
            0.03,
            0.03,
        );
    }
    block(irons, [at[0] + 0.5, at[1] - 0.44, 0.0], [0.3, 0.04, 1.1]);
    perch(shapes, plan);
}

/// Bamboo poles for a floor that runs to a point at the yoke, and stakes for sides.
pub(super) fn bullock_cart(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 1.35, plan.back + 1.2];
    let bamboo = shapes.fixed(STRAW);
    for k in 0..9 {
        let z = -0.6 + 0.15 * k as f32;
        let ends = x.map(|x| Vec3::new(x, 1.08, z));
        taper(bamboo, ends[0], ends[1], 0.045, 0.045);
    }
    let wood = shapes.fixed(TIMBER);
    for side in [-1.0, 1.0] {
        // The long side poles that meet before it.
        let back = Vec3::new(x[0] - 0.02, 1.0, 0.62 * side);
        let bend = Vec3::new(x[1], 1.0, 0.62 * side);
        let tip = Vec3::new(plan.front - 0.9, 1.25, 0.06 * side);
        taper(wood, back, bend, 0.05, 0.05);
        taper(wood, bend, tip, 0.05, 0.04);
    }
    for x in [x[0] + 0.1, plan.back, x[1] - 0.1] {
        block(wood, [x, 1.02, 0.0], [0.09, 0.08, 1.4]);
    }
    let long = [x[0] + 0.1, plan.back + 0.6];
    stakes(wood, long, [1.05, 1.72], [0.66, 0.74], 7);
    rails(wood, long, 1.4, 0.71);
    rails(wood, long, 1.7, 0.74);
    let at = |x, y, z| [plan.back + x, y, z];
    sacks(
        shapes,
        &[
            at(-0.95, 1.3, -0.34),
            at(-0.95, 1.3, 0.34),
            at(-0.28, 1.3, -0.34),
            at(-0.28, 1.3, 0.34),
            at(0.34, 1.3, -0.3),
            at(0.34, 1.3, 0.3),
            at(-0.62, 1.58, -0.2),
            at(-0.6, 1.6, 0.24),
            at(0.02, 1.6, 0.0),
            at(-0.36, 1.8, 0.02),
        ],
    );
}

const GOURD: [u8; 3] = [196, 112, 46];

/// A plain box between two wheels without spokes; Costa Rica's is painted all over.
pub(super) fn ox_cart(shapes: &mut Shapes, plan: Plan, cart: Cart) {
    let painted = cart == Cart::PaintedCart;
    let x = [plan.back - 1.08, plan.back + 1.02];
    let (wood, trim) = if painted {
        ([198, 78, 32], [30, 92, 150])
    } else {
        (TIMBER, OLD_TIMBER)
    };
    let (low, high) = (0.98, if painted { 1.44 } else { 1.06 });
    let side = 0.62;
    let b = shapes.fixed(wood);
    bed(b, x, low, side);
    if painted {
        boards(b, x, [low, high], side, [true, true]);
        garlands(shapes, x, [low, high], side);
        let b = shapes.fixed(trim);
        rails(b, x, high, side - 0.02);
        for x in x {
            let ends = [-side, side].map(|z| Vec3::new(x, high, z));
            taper(b, ends[0], ends[1], 0.03, 0.03);
        }
    } else {
        let b = shapes.fixed(trim);
        stakes(
            b,
            [x[0] + 0.06, x[1] - 0.3],
            [low - 0.1, 1.66],
            [0.58, 0.58],
            6,
        );
        rails(b, [x[0], x[1] - 0.28], 1.34, 0.58);
        rails(b, [x[0], x[1] - 0.28], 1.62, 0.58);
    }
    let beam = shapes.fixed(trim);
    span(
        beam,
        [x[0] - 0.1, low - 0.17, -0.08],
        [plan.back + 0.6, low - 0.06, 0.08],
    );
    let load = shapes.fixed(if painted { [122, 78, 44] } else { GOURD });
    if painted {
        // Coffee, heaped.
        oval(
            load,
            Vec3::new(plan.back - 0.25, high - 0.1, 0.0),
            Vec3::new(0.78, 0.24, 0.54),
        );
    } else {
        for k in 0..18 {
            let (row, z) = (k / 3, (k % 3) as f32 - 1.0);
            let p = [plan.back - 0.92 + 0.28 * row as f32, low + 0.13, 0.34 * z];
            oval(load, p.into(), Vec3::new(0.15, 0.13, 0.15));
        }
    }
    let at = body(cart).seat;
    self::seat(shapes, at, 1.2);
    let b = shapes.fixed(wood);
    for z in [-0.5, 0.5] {
        block(
            b,
            [at[0], (low + at[1]) / 2.0, z],
            [0.3, at[1] - low - 0.04, 0.05],
        );
    }
}

/// The flowers and leaves on a Costa Rican cart's sides.
fn garlands(shapes: &mut Shapes, x: [f32; 2], y: [f32; 2], side: f32) {
    use canvas::Canvas;
    let (middle, half) = ((x[0] + x[1]) / 2.0, (x[1] - x[0]) / 2.0);
    let v = (y[0] + y[1]) / 2.0;
    let sides = [(Vec3::Z, side), (Vec3::NEG_Z, -side)];
    for (out, z) in sides {
        let side = Canvas::new([middle, v, z], out);
        for (colour, inset) in [([250, 246, 232], 0.04), ([32, 104, 74], 0.075)] {
            let (w, h) = (2.0 * (half - inset), y[1] - y[0] - 2.0 * inset);
            side.panel(
                shapes.fixed(colour),
                if inset < 0.05 { 1 } else { 2 },
                [0.0, 0.0],
                [w, h],
            );
        }
        for k in -2..=2 {
            let u = 0.38 * k as f32;
            for petal in 0..6 {
                let turn = petal as f32 / 6.0;
                side.petal(
                    shapes.fixed([246, 200, 40]),
                    3,
                    [u, 0.0],
                    [0.15, 0.07],
                    turn,
                );
            }
            side.round(shapes.fixed([196, 40, 40]), 4, [u, 0.0], 0.045, [0.0, 1.0]);
        }
    }
}

/// A long bed on two beams that run on to the ox, with bales of rice.
pub(super) fn ox_dray(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 1.72, plan.back + 1.3];
    let wood = shapes.fixed(OLD_TIMBER);
    bed(wood, x, 1.1, 0.58);
    for z in [-0.6, 0.6] {
        span(wood, [x[0], 0.94, z - 0.05], [x[1], 1.1, z + 0.05]);
    }
    let bale = |shapes: &mut Shapes, x: f32, y: f32, z: f32| {
        let ends = [-0.36, 0.36].map(|d| Vec3::new(x + d, y, z));
        taper(shapes.fixed(STRAW), ends[0], ends[1], 0.21, 0.21);
        let rope = shapes.fixed([150, 122, 72]);
        for d in [-0.24, 0.0, 0.24] {
            let at = Vec3::new(x + d, y, z);
            taper(
                rope,
                at - Vec3::X * 0.018,
                at + Vec3::X * 0.018,
                0.222,
                0.222,
            );
        }
    };
    for k in 0..3 {
        let x = x[0] + 0.45 + 0.78 * k as f32;
        for z in [-0.38, 0.0, 0.38] {
            bale(shapes, x, 1.31, z);
        }
        for z in [-0.19, 0.19] {
            bale(shapes, x, 1.66, z);
        }
    }
    seat(shapes, body(Cart::OxDray).seat, 1.1);
}

/// A floor as high as a man's chest, over wheels to carry it through rivers and sand.
pub(super) fn high_cart(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 1.45, plan.back + 1.12];
    let wood = shapes.fixed(TIMBER);
    bed(wood, x, 1.5, 0.76);
    let dark = shapes.fixed(OLD_TIMBER);
    for z in [-0.72, 0.72] {
        span(dark, [x[0], 1.3, z - 0.05], [x[1], 1.44, z + 0.05]);
    }
    let long = [x[0] + 0.06, x[1] - 0.42];
    stakes(dark, long, [1.5, 1.92], [0.74, 0.82], 7);
    rails(dark, long, 1.72, 0.78);
    rails(dark, long, 1.92, 0.82);
    let green = shapes.fixed(MELON);
    for k in 0..24 {
        let (row, across) = (k / 4, (k % 4) as f32 - 1.5);
        let lift = if (k + row) % 3 == 0 { 0.06 } else { 0.0 };
        let p = [x[0] + 0.24 + 0.34 * row as f32, 1.66 + lift, 0.35 * across];
        oval(green, p.into(), Vec3::new(0.19, 0.165, 0.17));
    }
    for k in 0..12 {
        let (row, across) = (k / 3, (k % 3) as f32 - 1.0);
        let p = [x[0] + 0.45 + 0.36 * row as f32, 1.95, 0.36 * across];
        oval(green, p.into(), Vec3::new(0.19, 0.165, 0.17));
    }
    seat(shapes, body(Cart::HighCart).seat, 1.4);
}
