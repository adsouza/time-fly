//! London's red double-decker of today: low floor, two pairs of doors, dark window bands and
//! amber number displays.
use super::*;

pub const HEIGHT_M: f32 = 4.38;
/// Half its width (m).
pub const SIDE: f32 = 1.26;
/// Half its length (m).
const END: f32 = Kind::LowFloor.build().length_m as f32 / 2.0;
const WHEEL_M: f32 = 0.48;

pub(super) fn build(shapes: &mut Shapes) {
    let [mut red, mut glass, mut black] = [(); 3].map(|()| Builder::default());
    body(&mut red, &mut glass, &mut black);
    doors(&mut glass, &mut black);
    shapes.0.extend([
        (Paint::Fixed(RED), red),
        (Paint::Fixed(GLASS), glass),
        (Paint::Fixed(BLACK), black),
    ]);
    Frame::of(Kind::LowFloor, SIDE).wheels(shapes, WHEEL_M, GREY);
    for side in [-1.0, 1.0f32] {
        let white = shapes.fixed(WHITE);
        block(white, [END, 0.78, side * 0.9], [0.05, 0.17, 0.3]);
        let tail = shapes.fixed(TAIL);
        block(tail, [-END, 1.0, side * 1.0], [0.05, 0.42, 0.12]);
        block(tail, [-END, 3.95, side * 0.95], [0.05, 0.08, 0.2]);
        // Mirrors on arms ahead of the doors and the driver.
        let z = side * (SIDE + 0.17);
        let black = shapes.fixed(BLACK);
        block(black, [END + 0.02, 2.02, z], [0.12, 0.42, 0.2]);
        block(black, [END - 0.06, 2.26, side * SIDE], [0.05, 0.05, 0.4]);
    }
    let plate = [0.03, 0.12, 0.52];
    block(shapes.fixed(WHITE), [END + 0.01, 0.44, 0.0], plate);
    block(shapes.fixed(YELLOW), [-END - 0.01, 0.62, 0.0], plate);
    display::boards(shapes, Kind::LowFloor);
}

/// The red body with its dark window bands, and the pillars between the panes.
fn body(red: &mut Builder, glass: &mut Builder, black: &mut Builder) {
    let (f, b, s) = (END, END, SIDE);
    hull(
        black,
        &[
            level(0.24, f - 0.12, b - 0.12, s - 0.06, 0.2),
            level(0.36, f - 0.02, b - 0.02, s - 0.01, 0.2),
        ],
    );
    hull(
        red,
        &[
            level(0.34, f - 0.02, b - 0.02, s - 0.01, 0.2),
            level(1.12, f, b, s, 0.2),
        ],
    );
    hull(
        glass,
        &[
            level(1.12, f - 0.02, b - 0.02, s - 0.02, 0.2),
            level(2.12, f - 0.1, b - 0.02, s - 0.03, 0.22),
        ],
    );
    hull(
        red,
        &[
            level(2.12, f - 0.08, b, s - 0.01, 0.22),
            level(2.82, f - 0.13, b, s - 0.01, 0.24),
        ],
    );
    hull(
        glass,
        &[
            level(2.82, f - 0.15, b - 0.02, s - 0.03, 0.24),
            level(3.72, f - 0.33, b - 0.06, s - 0.06, 0.28),
        ],
    );
    hull(
        red,
        &[
            level(3.72, f - 0.31, b - 0.04, s - 0.04, 0.28),
            level(4.12, f - 0.42, b - 0.08, s - 0.08, 0.32),
            level(4.32, f - 0.62, b - 0.22, s - 0.26, 0.36),
            level(HEIGHT_M, f - 1.0, b - 0.5, s - 0.6, 0.4),
        ],
    );
    // The engine is behind the lower deck: no window there.
    block(red, [-b + 0.35, 1.62, 0.0], [0.68, 1.02, 2.0 * s - 0.42]);
    block(red, [-b + 0.62, 1.62, 0.0], [0.6, 1.02, 2.0 * s]);
    for k in 0..4 {
        let y = 1.3 + 0.1 * k as f32;
        block(black, [-b + 0.005, y, 0.0], [0.02, 0.04, 1.2]);
    }
    for k in 0..7 {
        let x = -b + 1.5 + 1.42 * k as f32;
        for side in [-1.0, 1.0] {
            block(black, [x, 3.27, side * (s - 0.045)], [0.07, 0.92, 0.03]);
            block(black, [x, 1.62, side * (s - 0.02)], [0.07, 1.02, 0.03]);
        }
    }
    // The front pillar of the upper deck's window.
    block(black, [f - 0.24, 3.27, 0.0], [0.05, 0.92, 0.06]);
}

/// The front and middle doors on the left: pairs of tall panes in dark frames.
fn doors(glass: &mut Builder, black: &mut Builder) {
    for (x, width) in [(END - 0.98, 1.2), (0.35, 1.3)] {
        block(black, [x, 1.24, -SIDE], [width + 0.14, 1.86, 0.05]);
        for half in [-1.0, 1.0] {
            let pane = [width / 2.0 - 0.07, 1.68, 0.05];
            block(glass, [x + half * width / 4.0, 1.24, -SIDE - 0.012], pane);
        }
    }
}
