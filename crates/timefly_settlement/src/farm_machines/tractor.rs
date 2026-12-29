//! Tractors of four periods, each with a harrow as wide as it can pull.
use super::*;
use timefly_core::settlement::farm_work::{Tractor, rounds::Reach};

/// The paints that tractors come in; the bare steel ones are mostly grey.
pub const TRACTOR_PAINTS: [Paint; 6] = [
    Paint {
        body: [46, 104, 48],
        rims: [238, 198, 34],
    },
    Paint {
        body: [176, 32, 30],
        rims: [214, 214, 208],
    },
    Paint {
        body: [34, 78, 152],
        rims: [226, 226, 222],
    },
    Paint {
        body: [214, 92, 26],
        rims: [224, 220, 204],
    },
    Paint {
        body: [174, 40, 36],
        rims: [176, 40, 36],
    },
    Paint {
        body: [122, 128, 132],
        rims: [170, 48, 40],
    },
];

/// The width (m) of each kind's harrow.
fn harrow_m(kind: Tractor) -> f32 {
    match kind {
        Tractor::Steel => 2.4,
        Tractor::Open => 2.8,
        Tractor::Cab => 4.0,
        Tractor::Modern => 6.0,
    }
}

/// The room a tractor of this `kind` takes to work its field.
pub fn tractor_reach(kind: Tractor) -> Reach {
    let (radius, around) = match kind {
        Tractor::Steel => (3.4, 2.8),
        Tractor::Open => (3.4, 3.0),
        Tractor::Cab => (4.4, 3.6),
        Tractor::Modern => (5.4, 4.2),
    };
    Reach {
        width: f64::from(harrow_m(kind)) - 0.2,
        radius,
        around,
    }
}

/// The wheels of a kind: its big ones, its front ones, and how far ahead those are.
fn wheels(kind: Tractor) -> (Wheel, Wheel, f32) {
    let wheel = |radius, width, track, lugs| Wheel {
        radius,
        width,
        track,
        lugs,
    };
    match kind {
        Tractor::Steel => (
            wheel(0.62, 0.3, 0.68, true),
            wheel(0.38, 0.13, 0.6, false),
            1.65,
        ),
        Tractor::Open => (
            wheel(0.76, 0.34, 0.76, true),
            wheel(0.4, 0.16, 0.68, false),
            2.05,
        ),
        Tractor::Cab => (
            wheel(0.92, 0.47, 0.88, true),
            wheel(0.55, 0.28, 0.82, true),
            2.5,
        ),
        Tractor::Modern => (
            wheel(1.04, 0.66, 0.98, true),
            wheel(0.78, 0.54, 0.95, true),
            2.95,
        ),
    }
}

/// A tractor of this `kind` and paint; one in the open has a `driver`.
pub fn tractor(kind: Tractor, paint: Paint, driver: Driver) -> Model {
    let (rear, front, base) = wheels(kind);
    let mut parts = Parts::default();
    match kind {
        Tractor::Steel => steel(&mut parts, paint, base),
        Tractor::Open => open(&mut parts, paint, base, rear),
        Tractor::Cab => cab(&mut parts, paint, base, rear),
        Tractor::Modern => modern(&mut parts, paint, base, rear, front),
    }
    // The axles, and the arms the harrow hangs on.
    for (wheel, x) in [(rear, 0.), (front, base)] {
        let (y, z) = (wheel.radius, wheel.track);
        parts.bar(IRON, [x, y, -z], [x, y, z], 0.07);
    }
    let hitch = -rear.radius - 0.35;
    let mut tool = Parts::default();
    for side in [-0.4, 0.4] {
        tool.bar(
            IRON,
            [-0.1, rear.radius * 0.8, side],
            [hitch, 0.62, side],
            0.03,
        );
    }
    tool.bar(
        IRON,
        [-0.1, rear.radius + 0.3, 0.],
        [hitch, 1.15, 0.],
        0.025,
    );
    let end = harrow(&mut tool, kind, paint, hitch);
    let driver = matches!(kind, Tractor::Steel | Tractor::Open).then(|| {
        let seat = if kind == Tractor::Steel { 0.98 } else { 1.06 };
        let hips = Vec3::new(-0.18, seat + 0.12, 0.);
        let wheel = Vec3::new(0.32, seat + 0.42, 0.);
        steering(&mut parts, Vec3::new(0.62, seat + 0.1, 0.), wheel);
        parts.block(BLACK, [-0.2, seat, 0.], [0.4, 0.05, 0.42]);
        parts.block(BLACK, [-0.38, seat + 0.1, 0.], [0.04, 0.2, 0.4]);
        parts.bar(IRON, [-0.2, 0.7, 0.], [-0.2, seat, 0.], 0.03);
        driver.seated(hips, wheel)
    });
    let pair = |wheel: Wheel| match kind {
        Tractor::Steel => wheel.spoked(paint.rims),
        _ => wheel.pair(paint.rims),
    };
    let (middle, half) = parts.bounds_with(driver.as_ref());
    let (tool_middle, tool_half) = tool.bounds();
    let axle = |wheel: Wheel, x: f32| Spinning {
        mesh: pair(wheel),
        at: Vec3::new(x, wheel.radius, 0.),
        radius: wheel.radius,
    };
    let wide = |wheel: Wheel, x: f32| {
        let half = Vec3::new(wheel.radius, wheel.radius, wheel.width / 2.);
        [-1., 1.].map(|side| (Vec3::new(x, wheel.radius, side * wheel.track), half * 0.92))
    };
    let slim = Vec3::new(half.x, half.y, half.z.min(rear.track - 0.1));
    let mut solid = vec![(middle, slim), (tool_middle, tool_half)];
    solid.extend(wide(rear, 0.));
    solid.extend(wide(front, base));
    Model {
        body: parts.mesh(),
        driver,
        tool: tool.mesh(),
        lift: 0.32,
        wheels: vec![axle(rear, 0.), axle(front, base)],
        reel: None,
        solid,
        base,
        track: rear.track,
        length: middle.x + half.x - end,
    }
}

/// The exhaust, straight up out of the hood.
fn stack(parts: &mut Parts, x: f32, z: f32, low: f32, high: f32) {
    parts.bar(IRON, [x, low, z], [x, low + (high - low) * 0.6, z], 0.05);
    parts.bar(BLACK, [x, low, z], [x, high, z], 0.03);
}

/// Two gangs of discs across the way in front of a rolling cage, under a frame. Returns where it
/// ends.
fn harrow(tool: &mut Parts, kind: Tractor, paint: Paint, hitch: f32) -> f32 {
    let width = harrow_m(kind);
    let frame = if kind == Tractor::Steel {
        IRON
    } else {
        paint.body
    };
    let disc = if kind == Tractor::Modern { 0.3 } else { 0.24 };
    let deep = disc * 0.72;
    let rows = [hitch - 0.35, hitch - 1.15];
    let half = width / 2.;
    for x in rows {
        tool.block(frame, [x, 0.62, 0.], [0.1, 0.1, width - 0.1]);
    }
    for z in [-half * 0.55, 0., half * 0.55] {
        let long = [hitch - rows[1] + 0.1, 0.09, 0.09];
        tool.block(frame, [(hitch + rows[1]) / 2., 0.62, z], long);
    }
    let n = (width / 0.26) as usize;
    for (row, x) in rows.into_iter().enumerate() {
        // The gangs throw the soil opposite ways.
        let slant = if row == 0 { 0.3f32 } else { -0.3 };
        for k in 0..n {
            let z = (k as f32 + 0.5) * width / n as f32 - half;
            let side = if z < 0. { -slant } else { slant };
            let axle = Vec3::new(side.sin(), 0., side.cos()) * 0.012;
            let at = Vec3::new(x - z.abs() * 0.12, deep, z);
            taper(tool.of(STEEL), at - axle, at + axle, disc, disc);
            if k % 3 == 1 {
                tool.bar(IRON, [at.x, deep, z], [x, 0.6, z], 0.025);
            }
        }
    }
    let end = rows[1] - 0.62;
    if kind != Tractor::Steel {
        // The cage that crumbles the clods behind them.
        for k in 0..8 {
            let (s, c) = (TAU * k as f32 / 8.).sin_cos();
            let (x, y) = (end + 0.17 * c, 0.17 + 0.17 * s);
            tool.bar(IRON, [x, y, -half + 0.05], [x, y, half - 0.05], 0.018);
        }
        for z in [-half * 0.55, half * 0.55] {
            tool.bar(frame, [rows[1], 0.62, z], [end, 0.2, z], 0.03);
        }
    }
    end - 0.2
}

/// A radiator, an engine and a tank on two wheels and two more, all of it bare.
fn steel(parts: &mut Parts, paint: Paint, base: f32) {
    let grey = paint.body;
    parts.block(grey, [base + 0.1, 0.98, 0.], [0.16, 0.72, 0.52]);
    parts.block(BLACK, [base + 0.19, 0.96, 0.], [0.02, 0.56, 0.42]);
    parts.block(grey, [base + 0.1, 1.37, 0.], [0.2, 0.08, 0.56]);
    parts.block(IRON, [0.95, 0.72, 0.], [1.5, 0.42, 0.34]);
    parts.block(IRON, [1.05, 1.02, 0.], [0.7, 0.26, 0.26]);
    parts.block(IRON, [0.0, 0.66, 0.], [0.7, 0.5, 0.46]);
    parts.body(
        grey,
        &[[base, 1.1, 1.38, 0.24], [0.6, 1.1, 1.36, 0.24]],
        0.09,
    );
    stack(parts, 1.1, 0.2, 1.1, 1.75);
    parts.bar(IRON, [1.45, 1.0, -0.22], [1.45, 1.55, -0.22], 0.06);
    let fenders = parts.of(grey);
    for side in [-1., 1.0f32] {
        fender(
            fenders,
            Vec3::new(0., 0.62, side * 0.68),
            0.7,
            0.32,
            [0.7, 2.7],
        );
    }
    parts.block(IRON, [-0.1, 0.62, 0.], [0.8, 0.05, 0.9]);
}

/// A rounded hood over the engine, big fenders and a seat between them.
fn open(parts: &mut Parts, paint: Paint, base: f32, rear: Wheel) {
    let nose = base + 0.42;
    parts.body(
        paint.body,
        &[
            [nose, 0.84, 1.3, 0.2],
            [nose - 0.12, 0.8, 1.38, 0.26],
            [0.62, 0.98, 1.46, 0.28],
        ],
        0.1,
    );
    parts.block(BLACK, [nose - 0.005, 1.06, 0.], [0.04, 0.36, 0.26]);
    parts.block(IRON, [base * 0.6, 0.82, 0.], [1.35, 0.42, 0.36]);
    parts.block(IRON, [0.1, 0.78, 0.], [1.0, 0.5, 0.5]);
    parts.pair(LAMP, [nose - 0.16, 1.16, 0.31], [0.1, 0.14, 0.12]);
    stack(parts, base * 0.62, 0.0, 1.4, 2.05);
    // The floor, and the dashboard over it.
    parts.block(paint.body, [0.5, 0.7, 0.], [0.5, 0.05, 1.0]);
    parts.block(paint.body, [0.6, 1.24, 0.], [0.06, 0.4, 0.5]);
    for side in [-1., 1.0f32] {
        let axle = Vec3::new(0., rear.radius, side * rear.track);
        fender(
            parts.of(paint.body),
            axle,
            rear.radius + 0.09,
            rear.width + 0.06,
            [0.5, 2.7],
        );
        parts.block(TAIL, [-0.72, 1.22, side * rear.track], [0.05, 0.08, 0.1]);
    }
}

/// A square hood, and a square cab with a white roof.
fn cab(parts: &mut Parts, paint: Paint, base: f32, rear: Wheel) {
    let nose = base + 0.6;
    parts.body(
        paint.body,
        &[
            [nose, 0.86, 1.5, 0.28],
            [nose - 0.06, 0.82, 1.56, 0.32],
            [0.75, 0.95, 1.66, 0.34],
        ],
        0.05,
    );
    parts.block(BLACK, [nose, 1.18, 0.], [0.03, 0.54, 0.46]);
    parts.pair(LAMP, [nose + 0.015, 1.02, 0.15], [0.03, 0.12, 0.14]);
    parts.block(IRON, [nose + 0.1, 0.72, 0.], [0.3, 0.34, 0.5]);
    parts.block(IRON, [base * 0.55, 0.86, 0.], [1.7, 0.44, 0.44]);
    parts.block(IRON, [0., 0.88, 0.], [1.1, 0.6, 0.6]);
    parts.pair(BLACK, [base * 0.6, 1.28, 0.335], [0.9, 0.4, 0.02]);
    stack(parts, 1.35, 0.26, 1.6, 2.6);
    parts.body(
        paint.body,
        &[[0.78, 0.92, 1.34, 0.6], [-0.72, 0.92, 1.34, 0.6]],
        0.04,
    );
    parts.body(
        GLASS,
        &[[0.74, 1.3, 2.42, 0.62], [-0.7, 1.3, 2.42, 0.62]],
        0.03,
    );
    for x in [0.74, -0.02, -0.7] {
        parts.pair(BLACK, [x, 1.86, 0.625], [0.07, 1.14, 0.03]);
    }
    parts.block(BLACK, [0.745, 1.86, 0.], [0.02, 1.14, 0.05]);
    let roof: &[_] = &[
        [0.86, 2.42, 2.52, 0.68],
        [0.6, 2.4, 2.6, 0.7],
        [-0.8, 2.4, 2.58, 0.7],
    ];
    parts.body([226, 224, 214], roof, 0.05);
    parts.pair(LAMP, [0.88, 2.44, 0.5], [0.04, 0.1, 0.16]);
    parts.bar(BEACON, [-0.6, 2.58, 0.5], [-0.6, 2.72, 0.5], 0.06);
    for side in [-1., 1.0f32] {
        let axle = Vec3::new(0., rear.radius, side * rear.track);
        fender(
            parts.of(paint.body),
            axle,
            rear.radius + 0.1,
            rear.width + 0.06,
            [0.6, 2.6],
        );
        parts.block(TAIL, [-0.88, 1.5, side * rear.track], [0.05, 0.1, 0.2]);
    }
    // The steps up to the door.
    for (x, y) in [(0.98, 0.42), (0.95, 0.7)] {
        parts.block(BLACK, [x, y, -0.66], [0.3, 0.04, 0.26]);
    }
}

/// A sloping nose between four big wheels, and a cab all of glass.
fn modern(parts: &mut Parts, paint: Paint, base: f32, rear: Wheel, front: Wheel) {
    let nose = base + 0.72;
    parts.body(
        paint.body,
        &[
            [nose, 0.98, 1.5, 0.26],
            [nose - 0.25, 0.92, 1.72, 0.36],
            [base - 0.5, 0.95, 1.94, 0.42],
            [0.95, 1.05, 2.05, 0.44],
        ],
        0.1,
    );
    parts.block(BLACK, [nose - 0.01, 1.24, 0.], [0.04, 0.36, 0.36]);
    for side in [-1., 1.0f32] {
        let lamp = Vec3::new(nose - 0.08, 1.5, side * 0.24);
        parts.of(LAMP).cuboid(
            lamp,
            Vec3::new(0.16, 0.08, 0.16),
            Quat::from_rotation_y(-side * 0.5),
        );
        parts.block(BLACK, [base - 0.35, 1.42, side * 0.405], [1.1, 0.42, 0.03]);
    }
    // Weights on the nose, and the frame.
    parts.block(IRON, [nose + 0.18, 0.86, 0.], [0.34, 0.42, 0.8]);
    parts.block(IRON, [base * 0.55, 0.92, 0.], [2.2, 0.44, 0.5]);
    parts.block(IRON, [0., 0.98, 0.], [1.3, 0.66, 0.7]);
    parts.pair(BLACK, [1.15, 0.82, 0.62], [1.1, 0.6, 0.42]);
    parts.body(
        GLASS,
        &[
            [1.02, 1.3, 2.86, 0.5],
            [0.86, 1.16, 2.92, 0.76],
            [-0.62, 1.16, 2.92, 0.78],
            [-0.84, 1.35, 2.88, 0.62],
        ],
        0.05,
    );
    for x in [0.84, -0.3] {
        parts.pair(BLACK, [x, 2.02, 0.775], [0.07, 1.76, 0.03]);
    }
    parts.body(
        paint.body,
        &[
            [1.16, 2.9, 3.0, 0.62],
            [0.9, 2.88, 3.12, 0.82],
            [-0.7, 2.88, 3.15, 0.84],
            [-0.98, 2.9, 3.04, 0.7],
        ],
        0.07,
    );
    for z in [-0.55, -0.35, 0.35, 0.55] {
        parts.block(LAMP, [1.12, 2.94, z], [0.06, 0.08, 0.14]);
    }
    parts.bar(BEACON, [-0.7, 3.12, -0.55], [-0.7, 3.28, -0.55], 0.06);
    parts.bar(IRON, [0.98, 1.3, 0.72], [0.98, 2.7, 0.72], 0.07);
    parts.bar(BLACK, [0.98, 2.7, 0.72], [0.94, 3.05, 0.74], 0.045);
    parts.pair(BLACK, [0.98, 2.35, 1.14], [0.08, 0.42, 0.22]);
    for (wheel, x, angles) in [(rear, 0., [0.7, 2.6]), (front, base, [0.9, 2.5])] {
        for side in [-1., 1.0f32] {
            let axle = Vec3::new(x, wheel.radius, side * wheel.track);
            let colour = if x == 0. { paint.body } else { BLACK };
            fender(
                parts.of(colour),
                axle,
                wheel.radius + 0.11,
                wheel.width + 0.04,
                angles,
            );
        }
    }
    parts.pair(TAIL, [-1.02, 1.72, 0.98], [0.05, 0.1, 0.3]);
    for k in 0..4 {
        parts.block(
            BLACK,
            [0.92, 0.45 + 0.24 * k as f32, -0.94],
            [0.34, 0.04, 0.2],
        );
    }
}
