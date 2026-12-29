//! A cab of 1929, close to a Checker Model K: an upright cabin behind a narrow bonnet, fenders
//! over its wire wheels that run into the steps, big lamps, and a spare wheel on its back.
use super::*;

/// Its height, and half its width with the fenders.
pub(super) const SIZE: [f32; 2] = [2.02, 0.88];
const END: f32 = Kind::Car(Car::ModelK).build().length_m as f32 / 2.0;
const WHEEL: f32 = 0.38;
/// How far the middle of a wheel is from the car's middle line.
const APART: f32 = 0.74;
/// Half the cabin's width, and its foot, belt and roof.
const SIDE: f32 = 0.74;
const FLOOR: f32 = 0.48;
const BELT: f32 = 1.16;
const ROOF: f32 = 1.72;
const TOP: f32 = 1.86;
/// Where the cabin starts and ends, and the bonnet starts.
const FRONT: f32 = 0.62;
const BACK: f32 = -1.72;
const NOSE: f32 = 1.92;

pub(super) fn build(shapes: &mut Shapes) {
    bonnet(shapes);
    cabin(shapes);
    let axles = Frame::of(Kind::Car(Car::ModelK), 0.0).axles;
    for z in [-1.0, 1.0] {
        for x in axles {
            wheel(shapes, x, z);
        }
        fenders(shapes, axles, z);
    }
    // The frame between them, and the bumpers.
    span(
        shapes.fixed(BLACK),
        [-END + 0.3, 0.36, -0.5],
        [NOSE + 0.1, 0.5, 0.5],
    );
    let chrome = shapes.fixed(CHROME);
    for (x, y) in [(END - 0.03, 0.44), (-END + 0.03, 0.44)] {
        for up in [0.0, 0.1] {
            block(chrome, [x, y + up, 0.0], [0.05, 0.05, 1.6]);
        }
        for z in [-0.42, 0.42] {
            block(
                chrome,
                [x - x.signum() * 0.2, y + 0.04, z],
                [0.4, 0.05, 0.05],
            );
        }
    }
    // The spare.
    let spare = |x: f32| Vec3::new(x, 0.86, 0.0);
    taper(
        shapes.fixed(TYRE),
        spare(BACK - 0.05),
        spare(BACK - 0.23),
        WHEEL,
        WHEEL,
    );
    taper(
        shapes.of(Paint::Livery),
        spare(BACK - 0.1),
        spare(BACK - 0.25),
        WHEEL * 0.7,
        WHEEL * 0.66,
    );
}

fn bonnet(shapes: &mut Shapes) {
    skin(
        shapes,
        Paint::Livery,
        &[
            shapes::s(NOSE, 0.5, 1.13, 0.34),
            shapes::s(FRONT, 0.5, 1.2, 0.56),
            shapes::s(FRONT - 0.1, 0.5, 1.2, 0.6),
        ],
    );
    // The radiator in its chrome shell.
    let shell = shapes.fixed(CHROME);
    hull(
        shell,
        &[
            level(0.5, NOSE + 0.08, -NOSE + 0.04, 0.33, 0.03),
            level(1.12, NOSE + 0.08, -NOSE + 0.04, 0.34, 0.03),
            level(1.2, NOSE + 0.06, -NOSE + 0.02, 0.22, 0.03),
        ],
    );
    let c = Canvas::new([NOSE + 0.08, 0.0, 0.0], Vec3::X);
    c.panel(shapes.fixed(BLACK), 1, [0.0, 0.82], [0.54, 0.56]);
    for z in [-1.0, 1.0] {
        // Louvres in the bonnet's sides.
        for k in 0..7 {
            let x = 0.86 + 0.12 * k as f32;
            let side = 0.565 - (x - FRONT) * 0.17;
            let slot = [x, 0.9, z * side];
            block(shapes.fixed(BLACK), slot, [0.03, 0.26, 0.02]);
        }
        let lamp = |x: f32| Vec3::new(x, 0.96, z * 0.52);
        let chrome = shapes.fixed(CHROME);
        taper(chrome, lamp(NOSE - 0.16), lamp(NOSE + 0.1), 0.06, 0.14);
        taper(
            shapes.fixed(LAMP),
            lamp(NOSE + 0.1),
            lamp(NOSE + 0.12),
            0.125,
            0.1,
        );
    }
    let bar = shapes.fixed(CHROME);
    block(bar, [NOSE - 0.02, 0.84, 0.0], [0.04, 0.04, 1.1]);
}

fn cabin(shapes: &mut Shapes) {
    let middle = (FRONT + BACK) / 2.0;
    let long = FRONT - BACK;
    // Painted up to the belt in one colour, and in the other above it.
    hull(
        shapes.of(Paint::Livery),
        &[
            level(FLOOR, FRONT, -BACK, SIDE - 0.04, 0.06),
            level(BELT, FRONT, -BACK, SIDE, 0.06),
        ],
    );
    let trim = shapes.of(Paint::Trim);
    hull(
        trim,
        &[
            level(BELT, FRONT + 0.01, 0.01 - BACK, SIDE + 0.01, 0.06),
            level(BELT + 0.07, FRONT + 0.01, 0.01 - BACK, SIDE + 0.01, 0.06),
        ],
    );
    hull(
        trim,
        &[
            level(BELT + 0.07, FRONT, -BACK, SIDE, 0.06),
            level(ROOF, FRONT - 0.06, -BACK, SIDE - 0.02, 0.06),
        ],
    );
    let roof = shapes.fixed(BLACK);
    hull(
        roof,
        &[
            level(ROOF, FRONT + 0.03, 0.02 - BACK, SIDE + 0.01, 0.08),
            level(ROOF + 0.09, FRONT - 0.04, -0.06 - BACK, SIDE - 0.06, 0.12),
            level(TOP, FRONT - 0.3, -0.34 - BACK, SIDE - 0.3, 0.14),
        ],
    );
    // A visor over the windscreen.
    block(roof, [FRONT + 0.09, ROOF - 0.03, 0.0], [0.2, 0.03, 1.36]);
    let glass = shapes.fixed(GLASS);
    let front = Canvas::new([FRONT, 0.0, 0.0], Vec3::X);
    front.panel(glass, 2, [0.0, 1.44], [1.22, 0.4]);
    let back = Canvas::new([BACK, 0.0, 0.0], Vec3::NEG_X);
    back.panel(glass, 2, [0.0, 1.46], [0.7, 0.28]);
    for out in SIDES {
        let c = Canvas::new([middle, 0.0, out.z * SIDE], out);
        let ahead = out.z;
        for (u, wide) in [(0.78, 0.5), (0.1, 0.62), (-0.62, 0.56)] {
            c.panel(shapes.fixed(GLASS), 2, [u * ahead, 1.45], [wide, 0.4]);
        }
        for u in [1.08, 0.46, -0.26, -0.96] {
            let seam = [u * ahead, (FLOOR + BELT) / 2.0];
            c.panel(shapes.fixed(BLACK), 2, seam, [0.014, BELT - FLOOR - 0.06]);
        }
        checks(shapes, c, long);
        let line = Line {
            at: Vec3::new(middle + 0.1, 0.78, 0.0) + out * (SIDE + 0.012),
            out,
            dot: 0.03,
        };
        line.write(shapes.of(Paint::Trim), "TAXI", 1.0);
    }
    // The light over the windscreen.
    block(
        shapes.of(Paint::Lit(GLOW)),
        [FRONT - 0.34, SIZE[0] - 0.09, 0.0],
        [0.14, 0.18, 0.5],
    );
    let line = Line {
        at: Vec3::new(FRONT - 0.264, SIZE[0] - 0.04, 0.0),
        out: Vec3::X,
        dot: 0.02,
    };
    line.write(shapes.fixed(BLACK), "TAXI", 1.0);
    for z in [-1.0, 1.0] {
        let tail = [BACK - 0.03, 0.82, z * 0.6];
        block(shapes.fixed(TAIL), tail, [0.08, 0.1, 0.1]);
    }
}

/// One row of checks under the belt.
fn checks(shapes: &mut Shapes, c: Canvas, long: f32) {
    const SQUARE: f32 = 0.08;
    let count = ((long - 0.14) / SQUARE) as usize;
    let start = -(count as f32) * SQUARE / 2.0;
    for k in 0..count {
        let colour = if k % 2 == 0 { BLACK } else { WHITE };
        let u = start + SQUARE * (k as f32 + 0.5);
        c.panel(shapes.fixed(colour), 3, [u, BELT - 0.09], [SQUARE; 2]);
    }
}

fn wheel(shapes: &mut Shapes, x: f32, z: f32) {
    let out = |m: f32| z * (APART + m);
    disc(shapes.fixed(TYRE), x, WHEEL, out(0.07), WHEEL, 0.14);
    disc(
        shapes.of(Paint::Trim),
        x,
        WHEEL,
        out(0.076),
        WHEEL * 0.72,
        0.1,
    );
    disc(shapes.fixed(CHROME), x, WHEEL, out(0.09), WHEEL * 0.2, 0.1);
}

/// Over each wheel a fender, and between them a step.
fn fenders(shapes: &mut Shapes, axles: [f32; 2], z: f32) {
    const WIDE: f32 = 0.27;
    let half = |side: f32| z * (APART - 0.005 + side * WIDE / 2.0);
    let black = shapes.fixed(BLACK);
    // The front one runs forward low and back down to the step, the back one down behind.
    for (axle, ends) in [(axles[0], [0.07, 0.42]), (axles[1], [0.05, 0.46])] {
        for (radius, up) in [(WHEEL + 0.1, true), (WHEEL + 0.07, false)] {
            b_arc(black, [axle, radius], ends, [half(-1.0), half(1.0)], up);
        }
    }
    let step = [
        (axles[0] - 0.4 + axles[1] + 0.4) / 2.0,
        0.4,
        z * (APART - 0.005),
    ];
    let long = axles[0] - axles[1] - 0.8;
    block(shapes.fixed(BLACK), step, [long, 0.05, WIDE]);
}

/// A band about an axle from one share of a turn to another, between two sides, looking `up`
/// or down.
fn b_arc(b: &mut Builder, [x, radius]: [f32; 2], ends: [f32; 2], sides: [f32; 2], up: bool) {
    let turned = (sides[1] > sides[0]) != up;
    b.sheet(1, 8, |s, t| {
        let t = if turned { 1.0 - t } else { t };
        let turn = std::f32::consts::TAU * (ends[0] + (ends[1] - ends[0]) * s);
        let z = sides[0] + (sides[1] - sides[0]) * t;
        Vec3::new(x + radius * turn.cos(), WHEEL + radius * turn.sin(), z)
    });
}
