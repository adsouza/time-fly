//! The Scheutz difference engine: the first calculating machine that printed its results to be
//! sold, built in Stockholm in 1853 and bought for the Dudley Observatory at Albany; Bryan Donkin
//! built a second like it in London in 1859 for the General Register Office.
//!
//! [`Engine::stand`] draws what stands still, a frame of open ironwork with five shelves of
//! fifteen number wheels, and lists the engine in [`Model::engines`]. What moves is
//! [`Engine::parts`], posed by the clock ([`Engine::pose`]): the crank with its flywheel, the
//! toothed wheel it drives, the two carrying pillars that slide to and fro along the front and
//! back, and every number wheel that ever changes. The wheels show a sum the machine really
//! works out ([`sums`]).
//!
//! Sizes: <https://www.si.edu/object/nmah_997042> (56 cm high, 170 cm long, 58 cm deep), the
//! layout from its pictures there and from Merzbach's *Georg Scheutz and the First Printing
//! Calculator* (<https://repository.si.edu/items/d3bd18bb-9a77-4ca1-82c9-54db5f6e6d42>).

mod sums;

use std::f32::consts::{PI, TAU};

use crate::doors::{Lamp, WARM};
use crate::geometry::Builder;
use crate::models::{Collider, Model};
use crate::parts::{block, face, lathe};
use crate::prelude::*;
use sums::{COLUMNS, PAGE, ROWS};

/// The machine's length, height and depth (m).
pub const SIZE: Vec3 = Vec3::new(1.70, 0.56, 0.58);

/// How long (s) one stroke takes, two to a result. The real machines took half a minute over a
/// result.
const STROKE_S: f64 = 6.0;
/// The share of a stroke that the pillars take to cross; they rest for what is left.
const CROSSING: f64 = 0.84;
/// How long (s) a wheel turns as the pillar goes by.
const TURNING_S: f64 = 0.7;
/// How long (s) the crank takes to go round.
const CRANK_S: f64 = 1.5;

/// A number wheel's radius and height (m).
const WHEEL_R: f32 = 0.036;
const WHEEL_H: f32 = 0.034;
/// One figure's share of the way round.
const TENTH: f32 = TAU / 10.0;
/// The leftmost column's place along `x`, and from one column to the next (m).
const FIRST_X: f32 = -0.475;
const PITCH_X: f32 = 0.083;
/// The foot of the lowest row's wheels, and from one row up to the next (m).
const LOWEST_Y: f32 = 0.098;
const PITCH_Y: f32 = 0.073;
/// The rails along the top.
const RAIL_Y: f32 = 0.462;
/// The left and right end frames' middles.
const ENDS_X: [f32; 2] = [-0.565, 0.775];
/// Where the pillars slide, before and behind the wheels.
const PILLAR_Z: f32 = 0.088;
/// The crank's axle: its height, and where the flywheel stands on it.
const AXLE_Y: f32 = 0.27;
const FLYWHEEL_X: f32 = -0.715;
const FLYWHEEL_R: f32 = 0.165;
const GEAR_X: f32 = -0.63;
const GEAR_R: f32 = 0.12;
/// The columns that the printing train reads: the result's first eight figures.
const PRINTED: usize = 8;

const BRASS: [u8; 3] = [201, 160, 84];
const WORN_BRASS: [u8; 3] = [168, 129, 66];
const INK: [u8; 3] = [34, 28, 22];
const STEEL: [u8; 3] = [150, 152, 155];
const PLINTH: [u8; 3] = [96, 52, 30];
const PLINTH_FOOT: [u8; 3] = [42, 30, 25];

/// Which of the machines it is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Make {
    /// The first, of 1853: a black iron frame.
    Stockholm,
    /// Donkin's of 1859: a green one.
    Donkin,
}

impl Make {
    const fn frame(self) -> [u8; 3] {
        match self {
            Make::Stockholm => [47, 46, 48],
            Make::Donkin => [62, 92, 66],
        }
    }
}

/// An engine at work.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Engine {
    /// The middle of its foot.
    pub at: Vec3,
    /// Its turn (radians, from `+x` toward `+z`): unturned, it runs along `x`, its crank at the
    /// low end and its figures facing `+z`.
    pub yaw: f32,
}

/// One of the engine's moving parts.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Piece {
    Flywheel,
    Gear,
    /// The pillar in front (0) or behind (1).
    Pillar(usize),
    Wheel {
        row: usize,
        column: usize,
    },
}

/// Its moving parts: the lowest row, the constant difference, never turns.
const PIECES: usize = 4 + (ROWS - 1) * COLUMNS;

fn piece(i: usize) -> Piece {
    match i {
        0 => Piece::Flywheel,
        1 => Piece::Gear,
        2 | 3 => Piece::Pillar(i - 2),
        _ => Piece::Wheel {
            row: (i - 4) / COLUMNS,
            column: (i - 4) % COLUMNS,
        },
    }
}

fn column_x(column: usize) -> f32 {
    FIRST_X + PITCH_X * column as f32
}

/// The foot of the wheels of `row`, the results on top.
fn row_y(row: usize) -> f32 {
    LOWEST_Y + PITCH_Y * (ROWS - 1 - row) as f32
}

/// Where the engine is in its page at `clock_s`: the stroke, and how far (0 to 1) through it.
fn stroke_at(clock_s: f64) -> (usize, f64) {
    let strokes = (clock_s / STROKE_S).rem_euclid((2 * PAGE) as f64);
    (strokes as usize % (2 * PAGE), strokes.fract())
}

/// How far (0 to 1) along the machine from its right end the pillar is that does the adding,
/// `through` a stroke: the units are added first.
fn crossing(through: f64) -> f32 {
    ((through / CROSSING).min(1.0)) as f32
}

/// The pillar's place along `x`, `along` its way from the right end.
fn pillar_x(along: f32) -> f32 {
    let half = 0.5 * PITCH_X;
    let (right, left) = (column_x(COLUMNS - 1) + half, column_x(0) - half);
    right + (left - right) * along
}

/// How far (radians) round the wheel at `row` and `column` has turned at `clock_s`: a tenth of
/// the way for each figure.
fn wheel_turn(row: usize, column: usize, clock_s: f64) -> f32 {
    let (stroke, through) = stroke_at(clock_s);
    let (shows, by) = sums::wheel(row, column, stroke);
    let along = (pillar_x(0.0) - column_x(column)) / (pillar_x(0.0) - pillar_x(1.0));
    let meets_s = f64::from(along) * CROSSING * STROKE_S;
    let done = ((through * STROKE_S - meets_s) / TURNING_S).clamp(0.0, 1.0) as f32;
    TENTH * (f32::from(shows) + f32::from(by) * done)
}

impl Engine {
    /// The lamplight on the parts that turn. A lamp of the room's would go round with them, so
    /// they take theirs from all sides, about as much as the still parts beside them.
    pub const GLOW: [Lamp; 6] = {
        let mut out = [Lamp {
            at: Vec3::ZERO,
            reach_m: 3.0,
            room: Collider {
                yaw: 0.0,
                centre: Vec3::ZERO,
                half: Vec3::splat(4.0),
                shell: None,
            },
            colour: WARM,
        }; 6];
        out[0].at = Vec3::new(3.0, 0.0, 0.0);
        out[1].at = Vec3::new(-3.0, 0.0, 0.0);
        out[2].at = Vec3::new(0.0, 3.0, 0.0);
        out[3].at = Vec3::new(0.0, -3.0, 0.0);
        out[4].at = Vec3::new(0.0, 0.0, 3.0);
        out[5].at = Vec3::new(0.0, 0.0, -3.0);
        out
    };

    /// The meshes its moving parts draw with, each about its own axis: [`Self::draws`] tells
    /// which part draws which.
    pub fn parts() -> Vec<Model> {
        vec![
            flywheel(),
            gear(),
            pillar(),
            number_wheel(false),
            number_wheel(true),
        ]
    }

    /// For each of its moving parts, the mesh of [`Self::parts`] that it draws.
    pub fn draws() -> Vec<usize> {
        (0..PIECES)
            .map(|i| match piece(i) {
                Piece::Flywheel => 0,
                Piece::Gear => 1,
                Piece::Pillar(_) => 2,
                Piece::Wheel { row: 0, column } if column < PRINTED => 4,
                Piece::Wheel { .. } => 3,
            })
            .collect()
    }

    /// Where moving part `part` stands at `clock_s`, in the model's space.
    pub fn pose(&self, part: usize, clock_s: f64) -> (Vec3, Quat) {
        let (at, turn) = match piece(part) {
            Piece::Flywheel => (
                Vec3::new(FLYWHEEL_X, AXLE_Y, 0.0),
                Quat::from_rotation_x((clock_s / CRANK_S).fract() as f32 * TAU),
            ),
            Piece::Gear => (
                Vec3::new(GEAR_X, AXLE_Y, 0.0),
                Quat::from_rotation_x((clock_s / STROKE_S).fract() as f32 * TAU),
            ),
            Piece::Pillar(side) => {
                let (stroke, through) = stroke_at(clock_s);
                let along = crossing(through);
                // A chain pulls one to the left as the other goes back.
                let along = if stroke % 2 == side {
                    along
                } else {
                    1.0 - along
                };
                let z = [PILLAR_Z, -PILLAR_Z][side];
                let turn = Quat::from_rotation_y(side as f32 * PI);
                (Vec3::new(pillar_x(along), 0.0, z), turn)
            }
            Piece::Wheel { row, column } => (
                Vec3::new(column_x(column), row_y(row), 0.0),
                Quat::from_rotation_y(wheel_turn(row, column, clock_s)),
            ),
        };
        // The model's +x toward +z is negative yaw about +Y.
        let facing = Quat::from_rotation_y(-self.yaw);
        (self.at + facing * at, facing * turn)
    }

    /// Stand an engine of `make` in `m`, `full` or as the plain box it is from afar.
    pub fn stand(self, m: &mut Model, make: Make, full: bool) {
        let mut own = Model::default();
        if full {
            still_parts(&mut own, make.frame());
        } else {
            let half = 0.5 * SIZE.with_y(0.0);
            let b = own.part(PLINTH);
            block(b, -half, half.with_y(0.055));
            let b = own.part(WORN_BRASS);
            block(
                b,
                Vec3::new(ENDS_X[0], 0.055, -0.1),
                Vec3::new(ENDS_X[1], RAIL_Y, 0.1),
            );
        }
        own.collide(Vec3::Y * (0.5 * SIZE.y), SIZE);
        own.raise(self.at.y);
        m.extend_placed(own, self.at.xz(), self.yaw);
        m.engines.push(self);
    }

    /// The engine carried by a move of the model it stands in: `place` moves a point, `yaw`
    /// turns it.
    pub fn placed(self, place: impl Fn(Vec3) -> Vec3, yaw: f32) -> Self {
        Engine {
            at: place(self.at),
            yaw: self.yaw + yaw,
        }
    }
}

/// What stands still: the plinth, the iron frame, the shelves and rings, the constant difference's
/// wheels, and the printing train.
fn still_parts(m: &mut Model, iron: [u8; 3]) {
    plinth(m);
    frame(m, iron);
    shelves(m, iron);
    for column in 0..COLUMNS {
        let row = ROWS - 1;
        let turn = Quat::from_rotation_y(wheel_turn(row, column, 0.0));
        let at = Vec3::new(column_x(column), row_y(row), 0.0);
        m.extend_tipped(number_wheel(false), |p| at + turn * p);
    }
    printing_train(m, iron);
}

/// The stepped wooden plinth it stands on.
fn plinth(m: &mut Model) {
    let half = 0.5 * SIZE;
    let slab = |b: &mut Builder, inset: f32, y0: f32, y1: f32| {
        block(
            b,
            Vec3::new(inset - half.x, y0, inset - half.z),
            Vec3::new(half.x - inset, y1, half.z - inset),
        );
    };
    slab(m.part(PLINTH_FOOT), 0.0, 0.0, 0.018);
    slab(m.part(PLINTH), 0.03, 0.018, 0.055);
}

/// The iron frame: two openwork ends, the bed and its grooved rails for the pillars, and the
/// rails along the top.
fn frame(m: &mut Model, iron: [u8; 3]) {
    let b = m.part(iron);
    let [left, right] = ENDS_X;
    for x in ENDS_X {
        for z in [-0.17_f32, 0.17] {
            block(
                b,
                Vec3::new(x - 0.014, 0.055, z - 0.016),
                Vec3::new(x + 0.014, RAIL_Y, z + 0.016),
            );
            // A foot flares out under each post.
            block(
                b,
                Vec3::new(x - 0.022, 0.055, z - 0.032),
                Vec3::new(x + 0.022, 0.075, z + 0.032),
            );
        }
        for y in [0.085, 0.27, 0.44] {
            block(
                b,
                Vec3::new(x - 0.011, y - 0.011, -0.17),
                Vec3::new(x + 0.011, y + 0.011, 0.17),
            );
        }
        // The two braces of an X in the lower bay.
        for lean in [-1.0_f32, 1.0] {
            let turn = Quat::from_rotation_x(lean * 0.45);
            b.cuboid(
                Vec3::new(x, 0.178, 0.0),
                Vec3::new(0.012, 0.014, 0.35),
                turn,
            );
        }
    }
    // The bed, with a groove before and behind the wheels.
    block(
        b,
        Vec3::new(left, 0.055, -0.115),
        Vec3::new(right, 0.075, 0.115),
    );
    for z in [-PILLAR_Z, PILLAR_Z] {
        for side in [-0.017, 0.017] {
            block(
                b,
                Vec3::new(left, 0.075, z + side - 0.004),
                Vec3::new(right, 0.086, z + side + 0.004),
            );
        }
        block(
            b,
            Vec3::new(left - 0.03, RAIL_Y, z - 0.012),
            Vec3::new(right + 0.07, RAIL_Y + 0.016, z + 0.012),
        );
    }
}

/// The shelves the wheels turn on, the fixed ring round the foot of each, and the shafts.
fn shelves(m: &mut Model, iron: [u8; 3]) {
    let b = m.part(iron);
    for row in 0..ROWS {
        let y = row_y(row);
        block(
            b,
            Vec3::new(ENDS_X[0], y - 0.013, -0.047),
            Vec3::new(ENDS_X[1], y - 0.006, 0.047),
        );
    }
    let b = m.part(WORN_BRASS);
    for row in 0..ROWS {
        let y = row_y(row);
        for column in 0..COLUMNS {
            let at = Vec2::new(column_x(column), 0.0);
            let ring = [(0.0405, y - 0.006), (0.0405, y - 0.001), (0.0, y - 0.001)];
            lathe(b, at, &ring, 12, 0.0);
        }
    }
    let b = m.part(STEEL);
    for column in 0..COLUMNS {
        let at = Vec2::new(column_x(column), 0.0);
        let top = if column < PRINTED {
            RAIL_Y + 0.03
        } else {
            RAIL_Y + 0.055
        };
        lathe(b, at, &[(0.0045, 0.075), (0.0045, top)], 6, 0.0);
    }
}

/// Over the wheels, the racks that carry the result's first figures back to the type, and the
/// table on which they are pressed into a strip.
fn printing_train(m: &mut Model, iron: [u8; 3]) {
    let y = RAIL_Y + 0.05;
    let b = m.part(BRASS);
    for column in 0..PRINTED {
        let x = column_x(column) + 0.028;
        block(
            b,
            Vec3::new(x - 0.004, y, -0.2),
            Vec3::new(x + 0.004, y + 0.012, 0.05),
        );
        // Its type wheel, behind the frame.
        let turn = Quat::from_rotation_z(0.5 * PI);
        b.cuboid(
            Vec3::new(x, y - 0.02, -0.205),
            Vec3::new(0.034, 0.012, 0.034),
            turn,
        );
    }
    let (left, right) = (column_x(0) - 0.02, column_x(PRINTED - 1) + 0.06);
    let b = m.part(iron);
    for z in [-0.225, -0.165] {
        block(
            b,
            Vec3::new(left - 0.02, y - 0.012, z - 0.006),
            Vec3::new(right + 0.02, y, z + 0.006),
        );
    }
    for x in [left - 0.02, right + 0.01] {
        block(
            b,
            Vec3::new(x, 0.055, -0.235),
            Vec3::new(x + 0.012, y, -0.205),
        );
    }
    let b = m.part(STEEL);
    block(
        b,
        Vec3::new(left, RAIL_Y - 0.05, -0.245),
        Vec3::new(right, RAIL_Y - 0.035, -0.17),
    );
}

/// A ring round the `x` axis: `teeth` blocks of `size` (along the axis, across, and out) at `r`.
fn rim(b: &mut Builder, r: f32, teeth: usize, size: Vec3) {
    for k in 0..teeth {
        let turn = Quat::from_rotation_x(TAU * k as f32 / teeth as f32);
        b.cuboid(
            turn * (Vec3::Y * r),
            Vec3::new(size.x, size.z, size.y),
            turn,
        );
    }
}

/// `n` spokes from the `x` axis out to `r`.
fn spokes(b: &mut Builder, n: usize, r: f32, wide: f32) {
    for k in 0..n {
        let turn = Quat::from_rotation_x(TAU * k as f32 / n as f32);
        let size = Vec3::new(0.012, r, wide);
        b.cuboid(turn * (Vec3::Y * (0.5 * r)), size, turn);
    }
}

/// The spoked flywheel on the crank's axle, with the crank and its wooden handle.
fn flywheel() -> Model {
    let mut m = Model::default();
    let b = m.part([47, 46, 48]);
    let sides = 24;
    let chord = 2.0 * (PI / sides as f32).tan() * (FLYWHEEL_R + 0.012);
    rim(b, FLYWHEEL_R, sides, Vec3::new(0.022, chord, 0.024));
    spokes(b, 6, FLYWHEEL_R, 0.014);
    let b = m.part(STEEL);
    let axle = Vec3::new(0.155, 0.018, 0.018);
    b.cuboid(Vec3::new(0.02, 0.0, 0.0), axle, Quat::IDENTITY);
    b.cuboid(
        Vec3::new(-0.058, 0.05, 0.0),
        Vec3::new(0.01, 0.12, 0.02),
        Quat::IDENTITY,
    );
    let b = m.part(PLINTH);
    b.cuboid(
        Vec3::new(-0.098, 0.1, 0.0),
        Vec3::new(0.075, 0.022, 0.022),
        Quat::IDENTITY,
    );
    m
}

/// The big toothed wheel that the crank drives and that pulls the pillars' chain.
fn gear() -> Model {
    let mut m = Model::default();
    let b = m.part(BRASS);
    let sides = 24;
    let chord = 2.0 * (PI / sides as f32).tan() * (GEAR_R + 0.006);
    rim(b, GEAR_R, sides, Vec3::new(0.012, chord, 0.016));
    rim(b, GEAR_R + 0.011, 48, Vec3::new(0.012, 0.008, 0.01));
    spokes(b, 4, GEAR_R, 0.016);
    rim(b, 0.012, 6, Vec3::new(0.03, 0.02, 0.012));
    m
}

/// A pillar, its face toward `-z`, with the arm for each row that turns and carries the wheels.
fn pillar() -> Model {
    let mut m = Model::default();
    let b = m.part(STEEL);
    block(
        b,
        Vec3::new(-0.013, 0.076, -0.011),
        Vec3::new(0.013, RAIL_Y, 0.011),
    );
    let b = m.part(BRASS);
    for row in 0..ROWS {
        let y = row_y(row) + 0.5 * WHEEL_H;
        block(
            b,
            Vec3::new(-0.02, y - 0.005, -0.04),
            Vec3::new(0.02, y + 0.005, 0.016),
        );
    }
    block(
        b,
        Vec3::new(-0.022, 0.087, -0.016),
        Vec3::new(0.022, 0.1, 0.016),
    );
    m
}

/// A number wheel on its foot, its nought toward `+z`; with the stepped snail of the printing
/// train over it on the same shaft if it `prints`.
fn number_wheel(prints: bool) -> Model {
    let mut m = Model::default();
    let b = m.part(BRASS);
    let front = 0.25 * TAU - 0.5 * TENTH;
    let profile = [
        (WHEEL_R - 0.004, 0.0),
        (WHEEL_R, 0.003),
        (WHEEL_R, WHEEL_H - 0.003),
        (WHEEL_R - 0.004, WHEEL_H),
        (0.012, WHEEL_H),
        (0.012, WHEEL_H + 0.008),
        (0.0, WHEEL_H + 0.008),
    ];
    lathe(b, Vec2::ZERO, &profile, 10, front);
    if prints {
        let foot = RAIL_Y + 0.03 - row_y(0);
        let at = |k: usize, out: f32| {
            Vec2::from_angle(front + TENTH * k as f32) * (0.012 + 0.0022 * out)
        };
        for k in 0..10 {
            let out = k as f32;
            let step = [Vec2::ZERO, at(k, out), at(k + 1, out)];
            crate::parts::prism(b, &step, foot, foot + 0.012, true);
        }
    }
    let ink = m.part(INK);
    let flat = WHEEL_R * (0.5 * TENTH).cos() + 0.0006;
    for figure in 0..10 {
        let turn = Quat::from_rotation_y(-TENTH * figure as f32);
        let on = |p: Vec2| turn * Vec3::new(p.x, 0.5 * WHEEL_H + p.y, flat);
        for [a, c] in strokes(figure) {
            let along = (c - a).normalize() * 0.5 * INK_M;
            let side = along.perp();
            let corners = [
                a - along - side,
                c + along - side,
                c + along + side,
                a - along + side,
            ];
            face(ink, &corners.map(on), turn * Vec3::Z);
        }
    }
    m
}

/// How wide (m) a figure's strokes are.
const INK_M: f32 = 0.0026;

/// The strokes of a figure, on a face 1 cm wide and 2 cm high about its middle.
fn strokes(figure: usize) -> Vec<[Vec2; 2]> {
    let lines: &[&[(f32, f32)]] = match figure {
        0 => &[&[
            (-0.4, 1.0),
            (0.4, 1.0),
            (1.0, 0.5),
            (1.0, -0.5),
            (0.4, -1.0),
            (-0.4, -1.0),
            (-1.0, -0.5),
            (-1.0, 0.5),
            (-0.4, 1.0),
        ]],
        1 => &[&[(-0.6, 0.6), (0.1, 1.0), (0.1, -1.0)]],
        2 => &[&[
            (-1.0, 0.6),
            (-0.4, 1.0),
            (0.4, 1.0),
            (1.0, 0.6),
            (1.0, 0.2),
            (-1.0, -1.0),
            (1.0, -1.0),
        ]],
        3 => &[
            &[
                (-1.0, 0.8),
                (-0.3, 1.0),
                (0.4, 1.0),
                (0.9, 0.6),
                (0.4, 0.1),
                (1.0, -0.4),
                (0.4, -1.0),
                (-0.4, -1.0),
                (-1.0, -0.7),
            ],
            &[(0.4, 0.1), (-0.3, 0.1)],
        ],
        4 => &[&[(0.4, -1.0), (0.4, 1.0), (-1.0, -0.4), (1.0, -0.4)]],
        5 => &[&[
            (0.9, 1.0),
            (-0.8, 1.0),
            (-0.9, 0.1),
            (0.4, 0.2),
            (1.0, -0.3),
            (0.5, -1.0),
            (-0.4, -1.0),
            (-1.0, -0.7),
        ]],
        6 => &[&[
            (0.8, 0.9),
            (0.0, 0.9),
            (-0.8, 0.3),
            (-1.0, -0.4),
            (-0.4, -1.0),
            (0.4, -1.0),
            (1.0, -0.4),
            (0.4, 0.1),
            (-0.9, -0.1),
        ]],
        7 => &[&[(-1.0, 1.0), (1.0, 1.0), (-0.2, -1.0)]],
        8 => &[&[
            (0.0, 0.1),
            (-0.8, 0.5),
            (-0.4, 1.0),
            (0.4, 1.0),
            (0.8, 0.5),
            (0.0, 0.1),
            (-1.0, -0.4),
            (-0.4, -1.0),
            (0.4, -1.0),
            (1.0, -0.4),
            (0.0, 0.1),
        ]],
        _ => &[&[
            (-0.8, -0.9),
            (0.0, -0.9),
            (0.8, -0.3),
            (1.0, 0.4),
            (0.4, 1.0),
            (-0.4, 1.0),
            (-1.0, 0.4),
            (-0.4, -0.1),
            (0.9, 0.1),
        ]],
    };
    let at = |&(x, y): &(f32, f32)| Vec2::new(0.005 * x, 0.0095 * y);
    lines
        .iter()
        .flat_map(|line| line.windows(2).map(move |w| [at(&w[0]), at(&w[1])]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wheel_part(row: usize, column: usize) -> usize {
        4 + row * COLUMNS + column
    }

    #[test]
    fn it_is_the_size_of_the_machine_and_every_mesh_is_drawn() {
        let mut m = Model::default();
        let engine = Engine {
            at: Vec3::Y,
            yaw: 0.0,
        };
        engine.stand(&mut m, Make::Stockholm, true);
        assert_eq!(m.engines, [engine]);
        let half = 0.5 * SIZE;
        for p in m.triangles().flatten() {
            assert!(
                p.x.abs() < half.x + 0.01 && p.z.abs() < half.z + 0.01,
                "{p}"
            );
            assert!((1.0..1.0 + SIZE.y).contains(&p.y), "{p}");
        }
        let (parts, draws) = (Engine::parts(), Engine::draws());
        assert_eq!(draws.len(), PIECES);
        for i in 0..parts.len() {
            assert!(draws.contains(&i), "mesh {i}");
        }
        let triangles: usize = draws.iter().map(|&i| parts[i].triangles().count()).sum();
        let still = m.triangles().count();
        assert!(triangles + still < 25_000, "{triangles} + {still}");
    }

    #[test]
    fn its_wheels_show_a_sum_and_turn_only_forward() {
        // Before the first stroke the result reads 3.00000000000000.
        for column in 0..COLUMNS {
            let shows = wheel_turn(0, column, 0.0) / TENTH;
            assert!((shows - if column == 0 { 3.0 } else { 0.0 }).abs() < 1e-4);
        }
        // Over a page no wheel ever turns back, and none jumps.
        let dt = 0.05;
        for (row, column) in [(0, 0), (0, 6), (0, 14), (1, 9), (2, 3), (3, 14)] {
            let mut last = wheel_turn(row, column, 0.0);
            for k in 1..(2.0 * PAGE as f64 * STROKE_S / dt) as usize + 40 {
                let now = wheel_turn(row, column, k as f64 * dt);
                let by = (now - last).rem_euclid(TAU);
                let most = 10.0 * TENTH * (dt / TURNING_S) as f32 + 1e-3;
                assert!(
                    by < most || by > TAU - 1e-3,
                    "row {row}, column {column}: {by}"
                );
                last = now;
            }
        }
    }

    #[test]
    fn a_figure_faces_the_reader() {
        let engine = Engine {
            at: Vec3::new(5.0, 1.0, -2.0),
            yaw: 0.0,
        };
        // The face of the 3 stands at -3 tenths; the wheel's turn brings it to the front.
        let (at, turn) = engine.pose(wheel_part(0, 0), 0.0);
        assert!(at.abs_diff_eq(Vec3::new(5.0 + FIRST_X, 1.0 + row_y(0), -2.0), 1e-5));
        let face = turn * (Quat::from_rotation_y(-3.0 * TENTH) * Vec3::Z);
        assert!(face.abs_diff_eq(Vec3::Z, 1e-5), "{face}");
        // Turned a quarter from +x toward +z, its front looks along -x.
        let turned = Engine {
            yaw: 0.25 * TAU,
            ..engine
        };
        let (at, turn) = turned.pose(wheel_part(0, 0), 0.0);
        assert!(at.abs_diff_eq(Vec3::new(5.0, 1.0 + row_y(0), -2.0 + FIRST_X), 1e-5));
        let face = turn * (Quat::from_rotation_y(-3.0 * TENTH) * Vec3::Z);
        assert!(face.abs_diff_eq(Vec3::NEG_X, 1e-5), "{face}");
    }

    #[test]
    fn the_pillars_pass_each_other_and_meet_each_wheel_as_it_turns() {
        let engine = Engine {
            at: Vec3::ZERO,
            yaw: 0.0,
        };
        for k in 0..240 {
            let t = k as f64 * 0.05;
            let (a, b) = (engine.pose(2, t).0, engine.pose(3, t).0);
            assert!((a.x + b.x - pillar_x(0.0) - pillar_x(1.0)).abs() < 1e-4);
            assert!(a.z > WHEEL_R && b.z < -WHEEL_R);
        }
        // The first stroke turns the second differences' units on as the front pillar comes by.
        let turns = |t: f64| wheel_turn(3, 14, t);
        assert_eq!(turns(0.0), turns(0.1));
        assert!(turns(1.5) > turns(0.0));
    }
}
