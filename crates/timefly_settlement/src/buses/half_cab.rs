//! The RT and the Routemaster: a bonnet with the driver's cab beside it, an open platform at
//! the back with the stair beside that, and a pale band between the decks.
use super::*;

/// What tells the two apart.
pub struct HalfCab {
    pub height: f32,
    /// Half its width (m).
    pub side: f32,
    band: [u8; 3],
    /// How far (m) the corners of its upper deck are rounded.
    round: f32,
    /// Half the width (m) of its radiator grille, and whether that stands in a bright surround
    /// of its own (the RT) or in the bonnet's front.
    grille: f32,
    surround: bool,
}

pub const RT: HalfCab = HalfCab {
    height: 4.4,
    side: 1.145,
    band: CREAM,
    round: 0.34,
    grille: 0.3,
    surround: true,
};
pub const ROUTEMASTER: HalfCab = HalfCab {
    height: 4.38,
    side: 1.215,
    band: WHITE,
    round: 0.24,
    grille: 0.36,
    surround: false,
};

/// Heights (m) of the lower deck's windows, the band and the upper deck's windows.
const LOWER: [f32; 2] = [1.36, 2.12];
const BAND: [f32; 2] = [2.18, 2.28];
const UPPER: [f32; 2] = [2.96, 3.66];
/// The platform's floor (m), and how much of the bus's length it and the bonnet take.
const FLOOR_M: f32 = 0.36;
const PLATFORM_M: f32 = 1.3;
const BONNET_M: f32 = 1.5;

pub(super) fn build(kind: Kind, shapes: &mut Shapes) {
    let make = if kind == Kind::Rt { RT } else { ROUTEMASTER };
    let frame = Frame::of(kind, make.side);
    decks(shapes, &make, frame.end);
    platform(shapes, make.side, frame.end);
    cab(shapes, make.side, frame.end);
    bonnet(shapes, &make, frame.end);
    frame.wheels(shapes, 0.5, RED);
    display::boards(shapes, kind);
    let middle = (frame.axles[0] + frame.axles[1]) / 2.0;
    display::owner(shapes, "LONDON TRANSPORT", [middle, 1.14, make.side], 0.026);
}

/// Both saloons, their windows and the roof.
fn decks(shapes: &mut Shapes, make: &HalfCab, end: f32) {
    let (s, r) = (make.side, make.round);
    let (front, back) = (end - BONNET_M, end - PLATFORM_M);
    let red = shapes.fixed(RED);
    hull(
        red,
        &[
            level(0.36, front, back, s - 0.02, 0.04),
            level(LOWER[0], front, back, s, 0.04),
        ],
    );
    hull(
        red,
        &[
            level(LOWER[1], front, back, s, 0.04),
            level(BAND[0], front, back, s, 0.04),
        ],
    );
    hull(
        red,
        &[
            level(BAND[1], end - 0.02, end - 0.01, s, r * 0.6),
            level(UPPER[0], end - 0.04, end - 0.03, s, r * 0.7),
        ],
    );
    hull(
        red,
        &[
            level(UPPER[1], end - 0.16, end - 0.1, s - 0.03, r),
            level(UPPER[1] + 0.3, end - 0.28, end - 0.2, s - 0.08, r),
            level(make.height - 0.12, end - 0.55, end - 0.45, s - 0.3, r + 0.1),
            level(make.height, end - 1.0, end - 0.9, s - 0.65, r + 0.1),
        ],
    );
    hull(
        shapes.fixed(make.band),
        &[
            level(BAND[0], end - 0.02, end - 0.01, s + 0.006, r * 0.6),
            level(BAND[1], end - 0.02, end - 0.01, s + 0.006, r * 0.6),
        ],
    );
    let glass = shapes.fixed(GLASS);
    hull(
        glass,
        &[
            level(LOWER[0], front - 0.02, back - 0.02, s - 0.03, 0.04),
            level(LOWER[1], front - 0.02, back - 0.02, s - 0.03, 0.04),
        ],
    );
    hull(
        glass,
        &[
            level(UPPER[0], end - 0.07, end - 0.05, s - 0.03, r * 0.7),
            level(UPPER[1], end - 0.19, end - 0.12, s - 0.06, r),
        ],
    );
    posts(shapes, s, end);
}

/// The red posts between the windows, five to a side.
fn posts(shapes: &mut Shapes, s: f32, end: f32) {
    let red = shapes.fixed(RED);
    let middle = |[low, high]: [f32; 2]| ((low + high) / 2.0, high - low);
    let ((low_y, low), (high_y, high)) = (middle(LOWER), middle(UPPER));
    for k in 0..=4 {
        let t = k as f32 / 4.0;
        let lower = (-end + PLATFORM_M + 0.06).lerp(end - BONNET_M - 0.06, t);
        let upper = (-end + 0.45).lerp(end - 0.5, t);
        for z in [-s + 0.02, s - 0.02] {
            block(red, [lower, low_y, z], [0.1, low, 0.04]);
            block(red, [upper, high_y, z * 0.985], [0.1, high, 0.04]);
        }
    }
    // Those at the ends lean with the glass.
    for z in [-s + 0.2, 0.0, s - 0.2] {
        for (low, high) in [(end - 0.09, end - 0.21), (-end + 0.07, -end + 0.14)] {
            let [low, high] = [(low, UPPER[0]), (high, UPPER[1])].map(|(x, y)| Vec3::new(x, y, z));
            taper(red, low, high, 0.05, 0.05);
        }
    }
}

/// The open platform: its floor, the way into the saloon, the pole to hold on by, and the stair
/// behind its panel on the right.
fn platform(shapes: &mut Shapes, s: f32, end: f32) {
    let front = -end + PLATFORM_M;
    let floor = [front, FLOOR_M, s - 0.06];
    span(shapes.fixed(WOOD), [-end + 0.04, 0.29, -s + 0.02], floor);
    let red = shapes.fixed(RED);
    span(
        red,
        [-end + 0.02, 0.3, 0.12],
        [front + 0.02, BAND[0], s - 0.005],
    );
    // The bumper bar round its back.
    span(red, [-end, 0.28, -s + 0.05], [-end + 0.05, 0.4, s - 0.03]);
    // The open way in, dark, and the stair's first steps.
    let black = shapes.fixed(BLACK);
    span(black, [front - 0.015, 0.4, -0.66], [front, 2.08, 0.0]);
    for k in 0..4 {
        let (x, y) = (front - 0.3 - 0.2 * k as f32, FLOOR_M + 0.24 * k as f32);
        span(black, [x - 0.2, y, 0.02], [x, y + 0.24, 0.13]);
    }
    let pole = |x: f32, z: f32| [Vec3::new(x, FLOOR_M, z), Vec3::new(x, BAND[0], z)];
    for [low, high] in [
        pole(-end + 0.62, -s + 0.1),
        pole(-end + 0.12, -0.12),
        pole(front - 0.06, -s + 0.1),
    ] {
        taper(shapes.fixed(WHITE), low, high, 0.022, 0.022);
    }
    let tail = shapes.fixed(TAIL);
    block(tail, [-end + 0.01, 1.0, s - 0.16], [0.04, 0.14, 0.12]);
    // Its number plate.
    let black = shapes.fixed(BLACK);
    block(black, [-end + 0.01, 0.72, 0.62], [0.04, 0.16, 0.5]);
}

/// The driver's cab, on the right.
fn cab(shapes: &mut Shapes, s: f32, end: f32) {
    let back = end - BONNET_M - 0.02;
    let (inner, outer) = (0.14, s - 0.005);
    let red = shapes.fixed(RED);
    span(red, [back, 0.5, inner], [end - 0.06, LOWER[0], outer]);
    for z in [inner, outer - 0.07] {
        for x in [back, end - 0.18] {
            span(red, [x, LOWER[0], z], [x + 0.08, BAND[0], z + 0.07]);
        }
    }
    span(
        shapes.fixed(GLASS),
        [back, LOWER[0], inner + 0.02],
        [end - 0.12, BAND[0], outer - 0.02],
    );
    // The windscreen's middle bar.
    let red = shapes.fixed(RED);
    let z = (inner + outer) / 2.0;
    span(red, [end - 0.13, 1.72, inner], [end - 0.1, 1.77, outer]);
    span(red, [end - 0.13, 1.77, z], [end - 0.1, BAND[0], z + 0.04]);
}

/// The bonnet and radiator on the left, the wings over the front wheels, and the lamps.
fn bonnet(shapes: &mut Shapes, make: &HalfCab, end: f32) {
    let (s, back) = (make.side, end - BONNET_M - 0.02);
    let (left, right) = (-s + 0.24, 0.16);
    let red = shapes.fixed(RED);
    span(red, [back, 0.5, left], [end - 0.1, 1.24, right]);
    span(
        red,
        [back, 1.24, left + 0.08],
        [end - 0.13, 1.34, right - 0.04],
    );
    span(
        red,
        [back, 1.34, left + 0.2],
        [end - 0.2, 1.4, right - 0.12],
    );
    // The wings, and the apron under them.
    span(
        red,
        [end - 1.42, 1.04, -s + 0.01],
        [end - 0.2, 1.12, left + 0.02],
    );
    span(
        red,
        [end - 0.26, 0.5, -s + 0.01],
        [end - 0.08, 1.12, left + 0.02],
    );
    span(
        red,
        [end - 0.14, 0.34, -s + 0.1],
        [end - 0.04, 0.56, s - 0.1],
    );
    let middle = (left + right) / 2.0;
    let grey = shapes.fixed(GREY);
    let half = make.grille;
    if make.surround {
        span(
            grey,
            [end - 0.12, 0.56, middle - half - 0.07],
            [end - 0.02, 1.4, middle + half + 0.07],
        );
    } else {
        span(
            grey,
            [end - 0.12, 0.6, middle - half - 0.03],
            [end - 0.06, 1.24, middle + half + 0.03],
        );
    }
    let face = if make.surround {
        end - 0.01
    } else {
        end - 0.05
    };
    let black = shapes.fixed(BLACK);
    span(
        black,
        [face - 0.05, 0.64, middle - half],
        [face, 1.2, middle + half],
    );
    let grey = shapes.fixed(GREY);
    for k in 0..7 {
        let z = middle + half * (k as f32 / 3.0 - 1.0) * 0.86;
        span(
            grey,
            [face, 0.64, z - 0.012],
            [face + 0.012, 1.2, z + 0.012],
        );
    }
    for z in [-s + 0.2, s - 0.24] {
        for (colour, radius, out) in [(GREY, 0.135, 0.0), (WHITE, 0.11, 0.02)] {
            let at = Vec3::new(end - 0.12, 0.84, z);
            let tip = at + Vec3::X * (0.09 + out);
            taper(shapes.fixed(colour), at, tip, radius, radius);
        }
    }
    let black = shapes.fixed(BLACK);
    block(black, [end - 0.03, 0.45, middle], [0.03, 0.12, 0.52]);
}
