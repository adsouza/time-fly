//! Carriages and vans on springs.
use super::*;

/// A closed body through `levels` of a floor, waist, sill, head and eaves, with a glazed band
/// between the sill and the head.
fn cabin(shapes: &mut Shapes, x: [f32; 2], side: f32, y: [f32; 5]) {
    let [floor, waist, sill, head, eaves] = y;
    let (front, back) = (x[1], -x[0]);
    let paint = shapes.of(Paint::Livery);
    hull(
        paint,
        &[
            level(floor, front - 0.16, back - 0.16, side - 0.12, 0.05),
            level(waist, front, back, side, 0.05),
            level(sill, front, back, side, 0.05),
        ],
    );
    hull(
        paint,
        &[
            level(head, front, back, side, 0.05),
            level(eaves, front, back, side, 0.05),
            level(eaves + 0.06, front - 0.14, back - 0.14, side - 0.14, 0.05),
        ],
    );
    hull(
        shapes.fixed(GLASS),
        &[
            level(sill, front - 0.03, back - 0.03, side - 0.03, 0.05),
            level(head, front - 0.03, back - 0.03, side - 0.03, 0.05),
        ],
    );
    // The posts between the panes.
    let (middle, high) = ((sill + head) / 2.0, head - sill);
    let long = x[1] - x[0];
    let paint = shapes.of(Paint::Livery);
    for share in [0.03, 0.3, 0.7, 0.97] {
        for z in [-side + 0.025, side - 0.025] {
            let x = x[0] + long * share;
            block(paint, [x, middle, z], [0.08, high, 0.05]);
        }
    }
    for x in x {
        for z in [-side + 0.05, side - 0.05] {
            block(paint, [x + (side * 0.0), middle, z], [0.05, high, 0.08]);
        }
    }
}

/// The lines of a door in the middle of both sides, with its handle.
fn door(shapes: &mut Shapes, x: f32, half: f32, y: [f32; 2], side: f32) {
    let trim = shapes.of(Paint::Trim);
    for z in [-side - 0.004, side + 0.004] {
        for x in [x - half, x + half] {
            block(
                trim,
                [x, (y[0] + y[1]) / 2.0, z],
                [0.02, y[1] - y[0], 0.012],
            );
        }
        block(trim, [x, y[1], z], [half * 2.0, 0.02, 0.012]);
    }
    let brass = shapes.fixed(LAMP);
    for z in [-side - 0.02, side + 0.02] {
        block(brass, [x - half + 0.09, y[1] - 0.1, z], [0.09, 0.025, 0.03]);
    }
}

/// A lamp on each side.
fn lamps(shapes: &mut Shapes, x: f32, y: f32, z: f32) {
    for z in [-z, z] {
        block(shapes.fixed(BLACK), [x, y, z], [0.13, 0.2, 0.12]);
        block(shapes.fixed(LAMP), [x + 0.05, y, z], [0.05, 0.13, 0.09]);
        block(shapes.fixed(BLACK), [x, y + 0.13, z], [0.07, 0.07, 0.07]);
    }
}

/// The driver's box: a bench over a boot, with a sloping board for the feet.
fn driving_seat(shapes: &mut Shapes, at: [f32; 3], floor: f32, wide: f32) {
    let [x, y, _] = at;
    let paint = shapes.of(Paint::Livery);
    let high = y - 0.05 - floor;
    block(
        paint,
        [x, floor + high / 2.0, 0.0],
        [0.42, high, wide - 0.14],
    );
    block(paint, [x + 0.46, y - 0.45, 0.0], [0.36, 0.04, wide - 0.06]);
    let up = Quat::from_rotation_z(1.0);
    paint.cuboid(
        Vec3::new(x + 0.68, y - 0.32, 0.0),
        Vec3::new(0.34, 0.04, wide - 0.06),
        up,
    );
    let cushion = shapes.fixed([72, 48, 36]);
    block(cushion, [x, y - 0.03, 0.0], [0.44, 0.07, wide]);
    let iron = shapes.fixed(BLACK);
    for z in [-wide / 2.0, wide / 2.0] {
        taper(
            iron,
            Vec3::new(x + 0.2, y, z),
            Vec3::new(x - 0.22, y + 0.2, z),
            0.016,
            0.016,
        );
    }
}

/// The long springs between a body and its axles, and the bar that joins those.
fn springs(shapes: &mut Shapes, plan: Plan, radius: [f32; 2], floor: f32) {
    let iron = shapes.fixed(BLACK);
    for (x, r) in [(plan.front, radius[0]), (plan.back, radius[1])] {
        for z in [-0.52, 0.52] {
            let (low, high) = (r + 0.1, floor.max(r + 0.2));
            for (a, b) in [(-0.4, 0.0), (0.4, 0.0)] {
                taper(
                    iron,
                    Vec3::new(x + a, high, z),
                    Vec3::new(x + b, low, z),
                    0.028,
                    0.028,
                );
            }
        }
    }
    let ends = [(plan.back, radius[1]), (plan.front, radius[0])];
    let [a, b] = ends.map(|(x, r)| Vec3::new(x, r + 0.02, 0.0));
    taper(iron, a, b, 0.035, 0.035);
}

pub(super) fn stagecoach(shapes: &mut Shapes, plan: Plan) {
    let middle = (plan.front + plan.back) / 2.0 - 0.05;
    let (half, side) = (0.82, 0.74);
    // Its body hangs between the axles and swells like a melon.
    let paint = shapes.of(Paint::Livery);
    let b = |half: f32| (middle + half, -(middle - half));
    let ring = |y: f32, h: f32, s: f32| {
        let (front, back) = b(h);
        level(y, front, back, s, 0.1)
    };
    hull(
        paint,
        &[
            ring(0.82, half * 0.55, side - 0.2),
            ring(0.98, half * 0.86, side - 0.08),
            ring(1.3, half, side),
            ring(1.52, half, side),
        ],
    );
    hull(
        paint,
        &[
            ring(2.04, half * 0.98, side - 0.02),
            ring(2.16, half * 0.96, side - 0.03),
            ring(2.24, half * 0.8, side - 0.2),
        ],
    );
    hull(
        shapes.fixed(GLASS),
        &[
            ring(1.52, half - 0.05, side - 0.05),
            ring(2.04, half - 0.07, side - 0.07),
        ],
    );
    let paint = shapes.of(Paint::Livery);
    for x in [-0.74, -0.27, 0.27, 0.74] {
        for z in [-side + 0.04, side - 0.04] {
            block(paint, [middle + x, 1.78, z], [0.13, 0.54, 0.05]);
        }
    }
    for x in [-half + 0.05, half - 0.05] {
        block(paint, [middle + x, 1.78, 0.0], [0.05, 0.54, 1.1]);
    }
    door(shapes, middle, 0.27, [0.95, 1.5], side);
    let trim = shapes.of(Paint::Trim);
    for z in [-side - 0.004, side + 0.004] {
        block(trim, [middle, 1.52, z], [half * 1.9, 0.035, 0.015]);
    }
    // The boots before and behind, and the luggage on the roof.
    let boot = shapes.fixed([52, 38, 30]);
    let back = plan.back - 0.88;
    span(boot, [back, 1.02, -0.56], [middle - half * 0.9, 1.72, 0.56]);
    let trunks = [
        ([-0.42, 2.38, -0.26], [0.62, 0.28, 0.42], [106, 70, 44]),
        ([0.28, 2.36, -0.22], [0.5, 0.24, 0.5], [70, 48, 38]),
        ([-0.34, 2.4, 0.3], [0.8, 0.32, 0.44], [136, 98, 60]),
        ([0.36, 2.37, 0.32], [0.44, 0.26, 0.4], [92, 40, 36]),
        ([-0.36, 2.64, 0.06], [0.5, 0.2, 0.5], [86, 62, 44]),
    ];
    for ([x, y, z], size, colour) in trunks {
        block(shapes.fixed(colour), [middle + x, y, z], size);
    }
    let iron = shapes.fixed(BLACK);
    rails(iron, [middle - 0.74, middle + 0.74], 2.42, 0.6);
    stakes(
        iron,
        [middle - 0.74, middle + 0.74],
        [2.18, 2.42],
        [0.6, 0.6],
        5,
    );
    let at = body(Cart::Stagecoach).seat;
    driving_seat(shapes, at, 1.02, 1.1);
    lamps(shapes, at[0] - 0.1, 1.72, 0.68);
    springs(shapes, plan, body(Cart::Stagecoach).wheels, 0.98);
}

pub(super) fn cab(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 0.42, plan.back + 1.12];
    let side = 0.66;
    cabin(shapes, x, side, [0.62, 0.9, 1.3, 1.86, 2.0]);
    door(shapes, (x[0] + x[1]) / 2.0, 0.31, [0.72, 1.3], side);
    let iron = shapes.fixed(BLACK);
    let long = [x[0] + 0.12, x[1] - 0.12];
    rails(iron, long, 2.18, 0.5);
    stakes(iron, long, [2.02, 2.18], [0.5, 0.5], 4);
    span(
        iron,
        [plan.back - 0.62, 0.72, -0.5],
        [x[0] + 0.04, 0.8, 0.5],
    );
    let at = body(Cart::Cab).seat;
    driving_seat(shapes, at, 0.86, 1.0);
    lamps(shapes, x[1] + 0.08, 1.5, side + 0.04);
    springs(shapes, plan, body(Cart::Cab).wheels, 0.72);
}

pub(super) fn hansom(shapes: &mut Shapes, plan: Plan) {
    let side = 0.6;
    let (back, front) = (plan.back - 0.42, plan.back + 0.86);
    let paint = shapes.of(Paint::Livery);
    // A step low before the seat, open above two leaning doors.
    let shell = |y: f32, front: f32, back: f32, s: f32| level(y, front, -back, s, 0.05);
    hull(
        paint,
        &[
            shell(0.6, front, plan.back - 0.12, side - 0.04),
            shell(0.72, front, plan.back - 0.3, side),
            shell(1.02, front - 0.06, back, side),
        ],
    );
    hull(
        paint,
        &[
            shell(1.02, front - 0.32, back, side),
            shell(1.42, front - 0.44, back, side),
        ],
    );
    let doors = Quat::from_rotation_z(0.35);
    let leaf = Vec3::new(0.05, 0.56, side * 0.98);
    for z in [-side / 2.0, side / 2.0] {
        paint.cuboid(Vec3::new(front - 0.12, 1.26, z), leaf, doors);
    }
    // The back, the sides with their panes and the roof, which runs out over the doors.
    span(paint, [back, 1.42, -side], [back + 0.05, 2.14, side]);
    for z in [-side, side - 0.045] {
        span(paint, [back, 1.42, z], [back + 0.32, 2.14, z + 0.045]);
        span(
            paint,
            [front - 0.5, 1.42, z],
            [front - 0.42, 2.14, z + 0.045],
        );
        span(paint, [back, 1.98, z], [front - 0.42, 2.14, z + 0.045]);
    }
    for z in [-side + 0.022, side - 0.022] {
        let pane = [front - back - 0.78, 0.56, 0.015];
        block(
            shapes.fixed(GLASS),
            [(back + front) / 2.0 - 0.06, 1.7, z],
            pane,
        );
    }
    let seat = shapes.fixed([92, 40, 36]);
    span(
        seat,
        [back + 0.05, 1.02, -side + 0.05],
        [back + 0.55, 1.2, side - 0.05],
    );
    span(
        seat,
        [back + 0.05, 1.2, -side + 0.05],
        [back + 0.17, 1.75, side - 0.05],
    );
    let roof = shapes.of(Paint::Livery);
    hull(
        roof,
        &[
            shell(2.14, front - 0.12, back - 0.02, side + 0.02),
            shell(2.2, front - 0.16, back, side),
            shell(2.26, front - 0.36, back + 0.16, side - 0.22),
        ],
    );
    // The driver's seat on its irons, up behind the roof.
    let [x, y, _] = body(Cart::Hansom).seat;
    block(
        shapes.fixed([72, 48, 36]),
        [x, y - 0.03, 0.0],
        [0.4, 0.07, 0.62],
    );
    let iron = shapes.fixed(BLACK);
    for z in [-0.3, 0.3] {
        taper(
            iron,
            Vec3::new(x, y - 0.05, z),
            Vec3::new(back + 0.03, 1.15, z),
            0.03,
            0.03,
        );
        taper(
            iron,
            Vec3::new(x - 0.12, y, z),
            Vec3::new(x - 0.14, y + 0.24, z),
            0.016,
            0.016,
        );
        // And the hoop on the roof that the reins go through.
        taper(
            iron,
            Vec3::new(front - 0.36, 2.22, 0.2 * z),
            Vec3::new(front - 0.36, 2.34, 0.2 * z),
            0.012,
            0.012,
        );
    }
    block(iron, [x + 0.34, y - 0.44, 0.0], [0.26, 0.04, 0.56]);
    block(iron, [x - 0.14, y + 0.24, 0.0], [0.03, 0.05, 0.62]);
    lamps(shapes, front - 0.5, 1.72, side + 0.07);
}

pub(super) fn omnibus(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 0.72, plan.back + 1.95];
    let side = 0.94;
    horses::saloon(shapes, [x[1], x[0]], side, [0.74, 1.08, 1.34, 1.96, 2.2]);
    let trim = shapes.of(Paint::Trim);
    for z in [-side - 0.002, side + 0.002] {
        block(
            trim,
            [(x[0] + x[1]) / 2.0, 1.2, z],
            [x[1] - x[0] - 0.2, 0.05, 0.02],
        );
    }
    let roof = shapes.fixed(CREAM);
    let shell = |y: f32, inset: f32| {
        level(
            y,
            x[1] + 0.1 - inset,
            -x[0] + 0.06 - inset,
            0.99 - inset,
            0.06,
        )
    };
    hull(roof, &[shell(2.2, 0.0), shell(2.26, 0.0), shell(2.36, 0.3)]);
    let at = body(Cart::Omnibus).seat;
    let paint = shapes.of(Paint::Livery);
    block(paint, [at[0] + 0.3, at[1] - 0.45, 0.0], [0.6, 0.05, 1.1]);
    block(paint, [at[0] + 0.6, at[1] - 0.32, 0.0], [0.04, 0.24, 1.1]);
    let cushion = shapes.fixed([72, 48, 36]);
    block(cushion, [at[0], at[1] - 0.05, 0.0], [0.4, 0.1, 1.1]);
    block(
        cushion,
        [at[0] - 0.24, at[1] + 0.16, 0.0],
        [0.06, 0.34, 1.1],
    );
    let step = shapes.fixed(BLACK);
    block(step, [plan.back - 0.9, 0.44, 0.0], [0.34, 0.05, 0.9]);
    for z in [-0.4, 0.4] {
        block(step, [plan.back - 0.78, 0.6, z], [0.04, 0.34, 0.04]);
    }
    lamps(shapes, x[1] + 0.06, 1.62, 0.7);
    springs(shapes, plan, body(Cart::Omnibus).wheels, 0.76);
}

pub(super) fn van(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 0.7, plan.back + 1.42];
    let side = 0.82;
    let paint = shapes.of(Paint::Livery);
    let shell = |y: f32, side: f32| level(y, x[1], -x[0], side, 0.03);
    hull(
        paint,
        &[shell(0.82, side - 0.1), shell(1.2, side), shell(2.2, side)],
    );
    // A roof that runs on over the driver, on two irons.
    let roof = shapes.of(Paint::Trim);
    let over = |y: f32, side: f32| level(y, x[1] + 0.76, -x[0] + 0.03, side, 0.03);
    hull(
        roof,
        &[
            over(2.2, side + 0.04),
            over(2.26, side + 0.04),
            over(2.42, 0.36),
            over(2.46, 0.1),
        ],
    );
    // A panel on each side, where the shop's name would stand.
    use canvas::Canvas;
    let middle = (x[0] + x[1]) / 2.0;
    for (out, z) in [(Vec3::Z, side), (Vec3::NEG_Z, -side)] {
        let wall = Canvas::new([middle, 1.7, z], out);
        wall.panel(shapes.of(Paint::Trim), 1, [0.0, 0.0], [1.76, 0.74]);
        wall.panel(shapes.of(Paint::Livery), 2, [0.0, 0.0], [1.68, 0.66]);
        wall.round(shapes.of(Paint::Trim), 3, [0.0, 0.0], 0.24, [0.0, 1.0]);
        wall.round(shapes.of(Paint::Livery), 4, [0.0, 0.0], 0.19, [0.0, 1.0]);
        for u in [-0.52, 0.52] {
            wall.diamond(shapes.of(Paint::Trim), 3, [u, 0.0], [0.34, 0.2]);
        }
    }
    let trim = shapes.of(Paint::Trim);
    for z in [-0.4, 0.4] {
        block(trim, [x[0] - 0.008, 1.55, z], [0.012, 1.1, 0.66]);
    }
    let at = body(Cart::DeliveryVan).seat;
    driving_seat(shapes, at, 0.86, 1.3);
    let iron = shapes.fixed(BLACK);
    for z in [-0.72, 0.72] {
        taper(
            iron,
            Vec3::new(x[1] + 0.72, 1.2, z),
            Vec3::new(x[1] + 0.72, 2.22, z),
            0.018,
            0.018,
        );
        taper(
            iron,
            Vec3::new(x[1], 1.0, z),
            Vec3::new(x[1] + 0.72, 1.2, z),
            0.025,
            0.025,
        );
    }
    lamps(shapes, x[1] + 0.05, 1.95, 0.72);
    springs(shapes, plan, body(Cart::DeliveryVan).wheels, 0.8);
}

/// Seats back to back over the axle, the driver's side ahead.
pub(super) fn tonga(shapes: &mut Shapes, plan: Plan) {
    let x = [plan.back - 0.8, plan.back + 0.9];
    let paint = shapes.of(Paint::Livery);
    bed(paint, x, 0.78, 0.62);
    for z in [-0.66, 0.62] {
        span(
            paint,
            [plan.back - 0.42, 0.78, z],
            [plan.back + 0.62, 1.22, z + 0.04],
        );
    }
    span(paint, [x[1] - 0.04, 0.78, -0.62], [x[1], 1.12, 0.62]);
    // Mudguards over the wheels.
    let trim = shapes.of(Paint::Trim);
    for z in [-0.84, 0.84] {
        for k in 0..6 {
            let turn = std::f32::consts::PI * (0.14 + 0.72 * (k as f32 + 0.5) / 6.0);
            let (s, c) = turn.sin_cos();
            let at = Vec3::new(plan.back + 0.76 * c, 0.68 + 0.76 * s, z);
            let size = Vec3::new(0.03, 0.32, 0.2);
            trim.cuboid(at, size, Quat::from_rotation_z(turn));
        }
    }
    let seats = shapes.fixed([148, 34, 40]);
    block(seats, [plan.back + 0.38, 1.12, 0.0], [0.44, 0.1, 1.2]);
    block(seats, [plan.back - 0.34, 1.12, 0.0], [0.44, 0.1, 1.2]);
    block(seats, [plan.back + 0.04, 1.4, 0.0], [0.12, 0.5, 1.2]);
    let wood = shapes.fixed(WOOD);
    block(wood, [plan.back + 0.02, 0.94, 0.0], [1.0, 0.3, 1.16]);
    let posts = [plan.back - 0.62, plan.back + 0.78];
    let brass = shapes.fixed(LAMP);
    stakes(brass, posts, [0.8, 2.34], [0.6, 0.6], 2);
    let top = |y: f32, inset: f32| {
        level(
            y,
            posts[1] + 0.12 - inset,
            -posts[0] + 0.1 - inset,
            0.7 - inset,
            0.06,
        )
    };
    hull(
        shapes.of(Paint::Livery),
        &[top(2.3, 0.0), top(2.38, 0.0), top(2.48, 0.26)],
    );
    // A fringe under its edge.
    let fringe = shapes.of(Paint::Trim);
    for z in [-0.7, 0.7] {
        span(
            fringe,
            [posts[0] - 0.1, 2.21, z - 0.008],
            [posts[1] + 0.12, 2.31, z + 0.008],
        );
    }
    for x in [posts[0] - 0.1, posts[1] + 0.12] {
        span(fringe, [x - 0.008, 2.21, -0.7], [x + 0.008, 2.31, 0.7]);
    }
    lamps(shapes, x[1] - 0.1, 1.3, 0.7);
}
