//! New York's ambulances: a Ford pickup's cab and a box on its back. The city's Emergency Medical
//! Service had them white with an orange and a blue stripe. The Fire Department, which took it
//! over in 1996, has them white over red with a gold, a white and a gold stripe between, and red
//! and white chevrons on the back.
//!
//! The colours are as Wikipedia's page on the FDNY's Bureau of EMS tells them. No source gives the
//! measures: they are close to photographs.
use super::canvas::Canvas;
use super::*;

pub const HEIGHT_M: f32 = 2.92;
/// Half its box's width (m), and its cab's.
pub const SIDE: f32 = 1.2;
const CAB: f32 = 1.0;
const END: f32 = Kind::Fdny.build().length_m as f32 / 2.0;
/// Where the box ends behind the cab, and its bottom and top.
const BOX_FRONT: f32 = 0.7;
const BOX: [f32; 2] = [0.62, 2.8];
/// The top of the bonnet, of the cab, and of the red below the stripes.
const BONNET: f32 = 1.32;
const CAB_TOP: f32 = 2.12;
const BAND: f32 = 1.2;

const FIRE_RED: [u8; 3] = [186, 18, 28];
const STRIPE_GOLD: [u8; 3] = [226, 178, 52];
const ORANGE: [u8; 3] = [240, 106, 24];
pub(super) const BLUE: [u8; 3] = [24, 58, 150];
const CHROME: [u8; 3] = [196, 200, 204];
/// Lamps that are out, and what they shine.
const LENS: [u8; 3] = [120, 24, 26];
const RED_LIGHT: [u8; 3] = [255, 40, 36];
const WHITE_LIGHT: [u8; 3] = [255, 250, 240];

/// Its two sides.
const SIDES: [Vec3; 2] = [Vec3::Z, Vec3::NEG_Z];

pub(super) fn build(kind: Kind, shapes: &mut Shapes) {
    let fire = kind == Kind::Fdny;
    cab(shapes, fire);
    body(shapes);
    let frame = Frame::of(kind, SIDE + 0.01);
    Frame {
        side: CAB + 0.02,
        axles: [frame.axles[0]; 2],
        ..frame
    }
    .wheels(shapes, 0.42, CHROME);
    Frame {
        axles: [frame.axles[1]; 2],
        ..frame
    }
    .wheels(shapes, 0.42, CHROME);
    for out in SIDES {
        side(shapes, out, fire);
    }
    front(shapes);
    back(shapes, fire);
    lamps(shapes);
}

/// The pickup's front: its bonnet, windscreen and doors.
fn cab(shapes: &mut Shapes, fire: bool) {
    let low = if fire { FIRE_RED } else { WHITE };
    let bonnet = END - 0.12;
    hull(
        shapes.fixed(low),
        &[
            level(0.5, bonnet - 0.06, -BOX_FRONT, CAB, 0.12),
            level(0.9, bonnet, -BOX_FRONT, CAB, 0.14),
            level(1.12, bonnet - 0.03, -BOX_FRONT, CAB, 0.16),
        ],
    );
    hull(
        shapes.fixed(WHITE),
        &[
            level(1.12, bonnet - 0.03, -BOX_FRONT, CAB, 0.16),
            level(BONNET, bonnet - 0.2, -BOX_FRONT, CAB - 0.06, 0.2),
        ],
    );
    hull(
        shapes.fixed(WHITE),
        &[
            level(BONNET - 0.04, 2.3, -BOX_FRONT, CAB - 0.04, 0.05),
            level(CAB_TOP - 0.08, 1.62, -BOX_FRONT, CAB - 0.16, 0.05),
            level(CAB_TOP, 1.5, -BOX_FRONT, CAB - 0.24, 0.08),
        ],
    );
    // Glass a little off the slanted cab: the windscreen and a window in each door.
    let glass = shapes.fixed(GLASS);
    let screen = |x: f32, y: f32, z: f32| Vec3::new(x + 0.02, y, z);
    let (low, high) = (CAB - 0.14, CAB - 0.24);
    let pane = [
        screen(2.24, 1.36, low),
        screen(2.24, 1.36, -low),
        screen(1.68, 1.98, -high),
        screen(1.68, 1.98, high),
    ];
    glass.add(&pane, &[[0, 1, 2], [0, 2, 3]]);
    for z in [-1.0, 1.0] {
        let at = |x: f32, y: f32, off: f32| Vec3::new(x, y, z * (off + 0.012));
        let window = [
            at(2.02, 1.38, CAB - 0.05),
            at(1.62, 1.94, CAB - 0.142),
            at(0.86, 1.94, CAB - 0.142),
            at(0.86, 1.38, CAB - 0.05),
        ];
        let faces = if z > 0.0 {
            [[0, 1, 2], [0, 2, 3]]
        } else {
            [[2, 1, 0], [3, 2, 0]]
        };
        glass.add(&window, &faces);
    }
    span(
        shapes.fixed(BLACK),
        [-END + 0.2, 0.34, -0.75],
        [END - 0.3, 0.64, 0.75],
    );
}

fn body(shapes: &mut Shapes) {
    let white = shapes.fixed(WHITE);
    let (front, back) = (BOX_FRONT, END - 0.12);
    hull(
        white,
        &[
            level(BOX[0], front, back, SIDE, 0.04),
            level(BOX[1] - 0.1, front, back, SIDE, 0.04),
            level(BOX[1], front - 0.08, back - 0.08, SIDE - 0.08, 0.04),
        ],
    );
    // An air conditioner on the roof.
    block(white, [-0.4, BOX[1] + 0.05, 0.0], [0.9, 0.14, 1.1]);
    // The step along each side, and the one behind.
    let tread = shapes.fixed(CHROME);
    for z in [-1.0, 1.0] {
        block(tread, [1.2, 0.46, z * 0.98], [1.0, 0.07, 0.3]);
    }
    block(tread, [-END + 0.1, 0.5, 0.0], [0.34, 0.12, 2.2]);
}

/// One side of the box: its stripes, doors and window, a star of life, and who runs it.
fn side(shapes: &mut Shapes, out: Vec3, fire: bool) {
    let c = Canvas::new([(BOX_FRONT - END + 0.12) / 2.0, 0.0, out.z * SIDE], out);
    let length = BOX_FRONT + END - 0.12 - 0.1;
    let cab = Canvas::new([1.72, 0.0, out.z * CAB], out);
    if fire {
        let low = BOX[0] + 0.02;
        c.panel(
            shapes.fixed(FIRE_RED),
            1,
            [0.0, (low + BAND) / 2.0],
            [length, BAND - low],
        );
        for (k, paint) in [STRIPE_GOLD, WHITE, STRIPE_GOLD].into_iter().enumerate() {
            let v = BAND + 0.05 + 0.09 * k as f32;
            c.panel(shapes.fixed(paint), 2, [0.0, v], [length, 0.06]);
        }
        cab.panel(
            shapes.fixed(STRIPE_GOLD),
            1,
            [-0.1 * out.z, 1.05],
            [1.9, 0.07],
        );
    } else {
        for (v, high, paint) in [(1.2, 0.2, ORANGE), (1.37, 0.1, BLUE)] {
            c.panel(shapes.fixed(paint), 1, [0.0, v], [length, high]);
        }
        cab.panel(shapes.fixed(ORANGE), 1, [-0.1 * out.z, 1.0], [1.9, 0.16]);
    }
    // The seams of its cupboards and of the side door, which has a window.
    let ahead = out.z;
    for (u, v, w, h) in [
        (-1.3, 1.7, 0.02, 1.9),
        (0.62, 1.7, 0.02, 1.9),
        (1.36, 1.7, 0.02, 1.9),
    ] {
        c.panel(shapes.fixed(GREY), 3, [u * ahead, v], [w, h]);
    }
    c.panel(shapes.fixed(GLASS), 3, [0.99 * ahead, 2.0], [0.46, 0.5]);
    star(shapes, c, [-1.62 * ahead, 2.05], 0.25);
    // Mirrors on arms.
    let black = shapes.fixed(BLACK);
    let arm = |off: f32| out.z * (CAB + off);
    block(black, [1.95, 1.55, arm(0.24)], [0.08, 0.34, 0.2]);
    block(black, [1.95, 1.45, arm(0.08)], [0.04, 0.04, 0.2]);
}

/// The star of life: three bars across one another, `size` m from its middle to its tips.
fn star(shapes: &mut Shapes, c: Canvas, [u, v]: [f32; 2], size: f32) {
    for k in 0..3 {
        let (s, cos) = (std::f32::consts::PI * k as f32 / 3.0).sin_cos();
        let (half, wide) = (size, size * 0.27);
        let at =
            |along: f32, across: f32| [u + s * along + cos * across, v + cos * along - s * across];
        let bar = [
            at(-half, -wide),
            at(-half, wide),
            at(half, wide),
            at(half, -wide),
        ];
        c.shape(shapes.fixed(BLUE), 3, &bar);
    }
    // The staff in it.
    c.panel(shapes.fixed(WHITE), 4, [u, v], [size * 0.1, size * 1.3]);
}

fn front(shapes: &mut Shapes) {
    let chrome = shapes.fixed(CHROME);
    block(chrome, [END - 0.06, 0.6, 0.0], [0.16, 0.26, 2.04]);
    let c = Canvas::new([END - 0.12, 0.0, 0.0], Vec3::X);
    c.panel(shapes.fixed(BLACK), 2, [0.0, 0.92], [1.1, 0.34]);
    for k in 0..3 {
        c.panel(
            shapes.fixed(CHROME),
            3,
            [0.0, 0.82 + 0.1 * k as f32],
            [1.06, 0.04],
        );
    }
    for u in [-0.72, 0.72] {
        c.panel(shapes.fixed(GREY), 2, [u, 0.9], [0.32, 0.36]);
        c.panel(shapes.fixed(WHITE), 3, [u, 0.94], [0.26, 0.2]);
        c.panel(shapes.fixed(ORANGE), 3, [u, 0.8], [0.26, 0.06]);
    }
}

fn back(shapes: &mut Shapes, fire: bool) {
    let c = Canvas::new([-END + 0.12, 0.0, 0.0], Vec3::NEG_X);
    let (low, high) = (BOX[0] + 0.04, 1.5);
    if fire {
        chevrons(shapes, c, low, high);
    } else {
        for (v, tall, paint) in [(1.2, 0.2, ORANGE), (1.37, 0.1, BLUE)] {
            c.panel(shapes.fixed(paint), 1, [0.0, v], [2.3, tall]);
        }
    }
    // Two doors, each with a window.
    for u in [-0.78, 0.0, 0.78] {
        c.panel(shapes.fixed(GREY), 3, [u, 1.55], [0.02, 1.75]);
    }
    for u in [-0.39, 0.39] {
        c.panel(shapes.fixed(GLASS), 3, [u, 1.92], [0.5, 0.5]);
    }
    for u in [-1.0, 1.0] {
        c.panel(shapes.fixed(TAIL), 3, [u, 0.86], [0.16, 0.24]);
        c.panel(shapes.fixed(ORANGE), 3, [u, 1.04], [0.16, 0.08]);
    }
}

/// Red and white stripes that climb to the middle, between heights `low` and `high`.
fn chevrons(shapes: &mut Shapes, c: Canvas, low: f32, high: f32) {
    const HALF: f32 = 1.14;
    const WIDE: f32 = 0.19;
    c.panel(
        shapes.fixed(WHITE),
        1,
        [0.0, (low + high) / 2.0],
        [2.0 * HALF, high - low],
    );
    let red = shapes.fixed(FIRE_RED);
    // A stripe climbs one for one: at `u` from the middle its foot is at `foot - u`.
    let count = ((high - low + HALF) / WIDE).ceil() as i32;
    for k in (0..count).step_by(2) {
        let foot = low + WIDE * k as f32;
        for mirrored in [false, true] {
            let mut outline = clipped([foot, foot + WIDE], [low, high], HALF);
            if mirrored {
                outline = outline.iter().rev().map(|&[u, v]| [-u, v]).collect();
            }
            if outline.len() > 2 {
                c.shape(red, 2, &outline);
            }
        }
    }
}

/// The part of the stripe `foot[0] < v + u < foot[1]` that lies in `0 < u < half` and between two
/// heights, counter-clockwise.
fn clipped(foot: [f32; 2], [low, high]: [f32; 2], half: f32) -> Vec<[f32; 2]> {
    let mut shape: Vec<[f32; 2]> = vec![[0.0, low], [half, low], [half, high], [0.0, high]];
    for (side, edge) in [(1.0, foot[0]), (-1.0, foot[1])] {
        let inside = |p: [f32; 2]| side * (p[0] + p[1] - edge);
        let mut kept = Vec::new();
        for (k, &p) in shape.iter().enumerate() {
            let q = shape[(k + 1) % shape.len()];
            let (a, b) = (inside(p), inside(q));
            if a >= 0.0 {
                kept.push(p);
            }
            if a * b < 0.0 {
                let t = a / (a - b);
                kept.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
            }
        }
        shape = kept;
    }
    shape
}

/// The lamps that flash on a call, half of them at a time, each over a dark lens.
fn lamps(shapes: &mut Shapes) {
    let mut lamp = |at: [f32; 3], size: [f32; 3], colour: [u8; 3], beat: bool| {
        let lens = if colour == WHITE_LIGHT { GREY } else { LENS };
        block(shapes.fixed(lens), at, size);
        let shine = shapes.of(Paint::Flash(colour, beat));
        block(shine, at, size.map(|s| s + 0.012));
    };
    for (k, u) in [-0.95, -0.57, -0.19, 0.19, 0.57, 0.95]
        .into_iter()
        .enumerate()
    {
        let colour = if k == 2 || k == 3 {
            WHITE_LIGHT
        } else {
            RED_LIGHT
        };
        // Across the box over the cab, and over the back doors.
        lamp(
            [BOX_FRONT + 0.03, 2.6, u],
            [0.08, 0.13, 0.3],
            colour,
            k % 2 == 0,
        );
        lamp([-END + 0.09, 2.6, u], [0.08, 0.13, 0.3], colour, k % 2 == 1);
    }
    for z in [-1.0, 1.0] {
        for (k, x) in [BOX_FRONT - 0.2, -END + 0.34].into_iter().enumerate() {
            let beat = (k == 0) == (z > 0.0);
            lamp(
                [x, 2.58, z * (SIDE + 0.02)],
                [0.26, 0.15, 0.06],
                RED_LIGHT,
                beat,
            );
        }
        // In the grille.
        lamp(
            [END - 0.09, 0.9, z * 0.36],
            [0.06, 0.09, 0.2],
            RED_LIGHT,
            z > 0.0,
        );
    }
}
