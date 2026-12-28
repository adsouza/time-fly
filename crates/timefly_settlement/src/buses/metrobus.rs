//! The Metrobus: a square red box with its engine at the back and doors at the front and in the
//! middle.
use super::*;

pub const HEIGHT_M: f32 = 4.38;
/// Half its width (m).
pub const SIDE: f32 = 1.25;
const END: f32 = Kind::Metrobus.build().length_m as f32 / 2.0;

const LOWER: [f32; 2] = [1.3, 2.14];
const UPPER: [f32; 2] = [2.9, 3.68];

pub(super) fn build(shapes: &mut Shapes) {
    body(shapes);
    windows(shapes);
    doors(shapes);
    Frame::of(Kind::Metrobus, SIDE).wheels(shapes, 0.5, RED);
    for z in [-0.92, 0.92] {
        block(shapes.fixed(WHITE), [END, 0.78, z], [0.05, 0.18, 0.36]);
        let tail = shapes.fixed(TAIL);
        block(tail, [-END, 1.04, z * 1.18], [0.05, 0.46, 0.13]);
        let black = shapes.fixed(BLACK);
        let out = z.signum() * (SIDE + 0.14);
        block(black, [END + 0.02, 1.95, out], [0.08, 0.34, 0.2]);
        block(
            black,
            [END - 0.04, 2.14, z.signum() * SIDE],
            [0.04, 0.04, 0.34],
        );
    }
    let plate = [0.03, 0.12, 0.52];
    block(shapes.fixed(WHITE), [END + 0.01, 0.5, 0.0], plate);
    block(shapes.fixed(YELLOW), [-END - 0.01, 0.6, 0.0], plate);
    display::boards(shapes, Kind::Metrobus);
}

fn body(shapes: &mut Shapes) {
    let (e, s) = (END, SIDE);
    hull(
        shapes.fixed(BLACK),
        &[
            level(0.28, e - 0.1, e - 0.1, s - 0.05, 0.1),
            level(0.42, e - 0.01, e - 0.01, s - 0.01, 0.1),
        ],
    );
    let red = shapes.fixed(RED);
    hull(
        red,
        &[
            level(0.4, e - 0.01, e - 0.01, s - 0.01, 0.1),
            level(LOWER[0], e, e, s, 0.1),
        ],
    );
    hull(
        red,
        &[
            level(LOWER[1], e - 0.05, e, s, 0.12),
            level(UPPER[0], e - 0.06, e, s, 0.12),
        ],
    );
    hull(
        red,
        &[
            level(UPPER[1], e - 0.12, e - 0.03, s - 0.02, 0.14),
            level(4.2, e - 0.2, e - 0.1, s - 0.06, 0.18),
            level(HEIGHT_M, e - 0.5, e - 0.4, s - 0.4, 0.2),
        ],
    );
    let glass = shapes.fixed(GLASS);
    hull(
        glass,
        &[
            level(LOWER[0], e - 0.02, e - 0.03, s - 0.03, 0.1),
            level(LOWER[1], e - 0.08, e - 0.03, s - 0.03, 0.12),
        ],
    );
    hull(
        glass,
        &[
            level(UPPER[0], e - 0.09, e - 0.03, s - 0.03, 0.12),
            level(UPPER[1], e - 0.15, e - 0.06, s - 0.05, 0.14),
        ],
    );
}

/// The red posts between the windows, and the engine's bay at the back, which has none.
fn windows(shapes: &mut Shapes) {
    let red = shapes.fixed(RED);
    let engine = -END + 1.1;
    span(
        red,
        [-END + 0.01, LOWER[0], -SIDE + 0.005],
        [engine, LOWER[1], SIDE - 0.005],
    );
    for k in 0..6 {
        let x = -END + 1.15 + 1.4 * k as f32;
        for z in [-SIDE + 0.02, SIDE - 0.02] {
            block(red, [x, 1.72, z], [0.1, 0.84, 0.04]);
            block(red, [x, 3.29, z], [0.1, 0.78, 0.04]);
        }
    }
    block(red, [END - 0.11, 3.29, 0.0], [0.06, 0.8, 0.08]);
    block(red, [END - 0.05, 1.72, -0.2], [0.06, 0.84, 0.07]);
    let black = shapes.fixed(BLACK);
    for k in 0..6 {
        let y = 0.62 + 0.1 * k as f32;
        block(black, [-END - 0.005, y, 0.0], [0.02, 0.05, 1.3]);
    }
}

/// Folding doors on the left, at the front and just behind the middle.
fn doors(shapes: &mut Shapes) {
    for (x, width) in [(END - 0.85, 1.2), (-0.35, 1.2)] {
        let black = shapes.fixed(BLACK);
        block(black, [x, 1.26, -SIDE], [width + 0.1, 1.78, 0.04]);
        for k in 0..4 {
            let pane = [width / 4.0 - 0.05, 1.62, 0.04];
            let at = x + width * (k as f32 - 1.5) / 4.0;
            block(shapes.fixed(GLASS), [at, 1.26, -SIDE - 0.012], pane);
        }
    }
}
