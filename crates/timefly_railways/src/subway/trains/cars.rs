//! The cars' models: sides with window and door openings to look in by, sliding door leaves, a
//! lit inside with its seats, poles and cards, and what hangs under the floor.

use bevy_math::{Vec2, Vec3};
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::subway::City;
use timefly_core::transport::subway::trains::{FLOOR_M, Stock};
use timefly_wording::books::{Binding, Print};
use timefly_wording::street_signs::StreetVoice;

use super::super::letters::{self, Board};
use super::super::paint::{ALL, Colour, Faces, Paint, STANDING, dim, rgb};
use super::super::posters;
use super::riders;
use super::shape::{DOOR_M, EAVE_M, FOOT_M, Finish, SKIN_M, Shape};
use super::{Car, Era, Fleet, Signs};

const BLACK: u32 = 0x14_16_18;
/// How many cars with different people in them there are besides the first.
const MIDDLES: usize = 3;
/// How bright the cars' own lamps leave their insides.
const INSIDE: f32 = 0.98;

/// The cars of a kind in a year.
pub fn fleet(stock: Stock, era: Era) -> Fleet {
    let shape = Shape::of(stock).painted_in(era.year);
    // One of a train's middle cars is first class.
    let car = |cab, variant| {
        let shape = if variant == 1 {
            shape.first_class()
        } else {
            shape
        };
        Works { shape, era, cab }.car(variant)
    };
    let (mut head, mut tail) = (Paint::default(), Paint::default());
    let front = shape.front_board();
    let two = !matches!(
        stock,
        Stock::LowV | Stock::Standard | Stock::R9 | Stock::Teak | Stock::Sprague
    );
    for z in [-0.8, 0.8f32] {
        let lamp = |paint: &mut Paint, x: f32, radius, colour| {
            disc(paint, &front, Vec2::new(x, 0.3), radius, 0.07, colour);
        };
        for x in if two { [z - 0.11, z + 0.11] } else { [z, z] } {
            lamp(&mut head, x, 0.085, dim(rgb(0xfff0cf), 2.2));
        }
        lamp(&mut tail, z, 0.07, dim(rgb(0xff2a1c), 1.5));
    }
    Fleet {
        cab: car(true, 0),
        middles: (1..=MIDDLES).map(|v| car(false, v)).collect(),
        head: head.mesh(),
        tail: tail.mesh(),
    }
}

/// Who prints the newspapers that people read on the trains of `stock`.
pub fn press(stock: Stock) -> StreetVoice {
    riders::press(Shape::of(stock).city())
}

/// The sheet of the covers of the books that people read on the trains of `stock` in `year`.
pub fn covers(stock: Stock, year: CalendarYear) -> Print {
    Print::Covers(press(stock), Binding::of(year.into()))
}

/// The signs of a train on `route`, on the cars that have any: the letters of the city's own
/// lines at first, and the coloured discs since 1967.
pub fn signs(stock: Stock, route: &str, era: Era) -> Option<Signs> {
    let shape = Shape::of(stock);
    let colours = match stock {
        Stock::LowV | Stock::Standard => return None,
        Stock::SeoulFirst => return Some(numbers(&shape, route)),
        _ if shape.city().has_two_scripts() => return Some(stripes(&shape, route)),
        _ if shape.city() == City::Paris => return Some(numbers(&shape, route)),
        Stock::R9 => [rgb(BLACK), rgb(0xf3efe0)],
        _ if era.black_signs() => letters::route(route).map(rgb),
        _ => [rgb(BLACK), rgb(0xf3efe0)],
    };
    let modern = stock.modern();
    let ink = if modern {
        dim(rgb(0xffa51f), 1.3)
    } else {
        rgb(0xf3efe0)
    };
    let express = ["2", "3", "4", "5", "A", "B", "D", "N", "Q"].contains(&route);
    let words = if express { "EXPRESS" } else { "LOCAL" };
    let sign = |paint: &mut Paint, board: &Board, at: Vec2, out: f32| {
        let half = Vec2::new(0.46, 0.105);
        board.panel(paint, at, half, out, rgb(BLACK));
        let ahead = Board {
            centre: board.centre + board.out * out,
            ..*board
        };
        ahead.disc(paint, at - Vec2::X * 0.33, 0.088, route, colours);
        ahead.write(paint, words, at + Vec2::X * 0.1, 0.085, 0.006, ink);
    };
    let (mut front, mut side) = (Paint::default(), Paint::default());
    let board = shape.front_board();
    board.panel(
        &mut front,
        Vec2::new(0.0, 2.02),
        Vec2::splat(0.17),
        0.05,
        rgb(BLACK),
    );
    let ahead = Board {
        centre: board.centre + board.out * 0.05,
        ..board
    };
    ahead.disc(&mut front, Vec2::new(0.0, 2.02), 0.155, route, colours);
    // Over the windows of the second stretch from each end, but where the city's name is.
    let spans = shape.spans();
    let [a, b] = spans[1].0;
    let sides: &[bool] = if shape.words.is_empty() {
        &[false, true]
    } else {
        &[]
    };
    for &right in sides {
        let board = shape.side_board(right);
        let x = (a + b) / 2.0;
        sign(&mut side, &board, Vec2::new(x, 1.92), 0.012);
        sign(&mut side, &board, Vec2::new(-x, 1.92), 0.012);
    }
    Some(Signs {
        front: front.mesh(),
        side: side.mesh(),
    })
}

/// What marks a train of line `route` in Beijing, Shanghai or Seoul: a stripe of its colour round
/// every car, up to the windows of Seoul's older ones, and today its number and its name.
fn stripes(shape: &Shape, route: &str) -> Signs {
    let colours = letters::route(route).map(rgb);
    let old_seoul = shape.stock == Stock::SeoulOld;
    let [low, high] = if old_seoul { [-0.1, 0.8] } else { [0.34, 0.52] };
    let (at, half) = ((low + high) / 2.0, (high - low) / 2.0);
    let (mut front, mut side) = (Paint::default(), Paint::default());
    let board = shape.front_board();
    let across = Vec2::new(shape.side_m * 0.985, half);
    let y = if old_seoul { at } else { 0.62 };
    board.panel(&mut front, Vec2::Y * y, across, 0.016, colours[0]);
    let modern = shape.stock.modern();
    if modern {
        let ahead = Board {
            centre: board.centre + board.out * 0.05,
            ..board
        };
        ahead.disc(&mut front, Vec2::Y * 1.97, 0.15, route, colours);
    }
    for right in [false, true] {
        let board = shape.side_board(right);
        let spans = shape.spans();
        for (i, &([a, b], _)) in spans.iter().enumerate() {
            let x = (a + b) / 2.0;
            let long = (b - a) / 2.0;
            let mut stripe = |y: f32, half: f32| {
                let half = Vec2::new(long, half);
                board.panel(
                    &mut side,
                    Vec2::new(x, y),
                    half,
                    0.006,
                    dim(colours[0], 0.9),
                );
            };
            stripe(at, half);
            if modern {
                stripe(2.06, 0.05);
            }
            if modern && (i == 1 || i + 2 == spans.len()) {
                let sign = Vec2::new(0.52, 0.1);
                let at = Vec2::new(x, 1.88);
                board.panel(&mut side, at, sign, 0.012, rgb(BLACK));
                let ahead = Board {
                    centre: board.centre + board.out * 0.012,
                    ..board
                };
                ahead.disc(&mut side, at - Vec2::X * 0.36, 0.082, route, colours);
                let ink = dim(rgb(0xffa51f), 1.3);
                let words = if shape.city() == City::Seoul {
                    "호선"
                } else {
                    "号线"
                };
                ahead.write(&mut side, words, at + Vec2::X * 0.1, 0.1, 0.006, ink);
            }
        }
    }
    Signs {
        front: front.mesh(),
        side: side.mesh(),
    }
}

/// The number of the line `route` on the front of Paris's trains, and of Seoul's first: white on a
/// dark plate at first, then in the line's colour, and today on the sides as well.
fn numbers(shape: &Shape, route: &str) -> Signs {
    let (mut front, mut side) = (Paint::default(), Paint::default());
    let colours = letters::route(route).map(rgb);
    let board = shape.front_board();
    let ahead = Board {
        centre: board.centre + board.out * 0.05,
        ..board
    };
    let at = Vec2::new(0.0, 1.98);
    if matches!(
        shape.stock,
        Stock::Teak | Stock::Sprague | Stock::SeoulFirst
    ) {
        board.panel(&mut front, at, Vec2::splat(0.17), 0.045, rgb(0x1d2c4c));
        ahead.disc(&mut front, at, 0.15, route, [rgb(0x1d2c4c), rgb(0xf3efe0)]);
    } else {
        ahead.disc(&mut front, at, 0.15, route, colours);
    }
    if shape.stock.modern() {
        let spans = shape.spans();
        for right in [false, true] {
            let board = shape.side_board(right);
            for k in [1, spans.len() - 2] {
                let [a, b] = spans[k].0;
                let at = Vec2::new((a + b) / 2.0, 1.92);
                board.panel(&mut side, at, Vec2::new(0.4, 0.1), 0.012, rgb(BLACK));
                let ahead = Board {
                    centre: board.centre + board.out * 0.012,
                    ..board
                };
                ahead.disc(&mut side, at, 0.082, route, colours);
            }
        }
    }
    Signs {
        front: front.mesh(),
        side: side.mesh(),
    }
}

/// A round lamp on a board.
fn disc(paint: &mut Paint, board: &Board, at: Vec2, radius: f32, out: f32, colour: Colour) {
    const SIDES: usize = 12;
    let rim: Vec<_> = (0..SIDES)
        .map(|i| {
            let (s, c) = (i as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
            let p = board.at(at + Vec2::new(c, s) * radius, out);
            (p, colour, Vec2::ZERO)
        })
        .collect();
    paint.face(&rim, board.out);
}

impl Shape {
    /// The front of a cab, from the middle of its floor.
    fn front_board(&self) -> Board {
        Board {
            centre: Vec3::X * self.half_m,
            along: -Vec3::Z,
            out: Vec3::X,
        }
    }

    /// A side seen from outside, from the middle of its floor.
    fn side_board(&self, right: bool) -> Board {
        let s = if right { 1.0 } else { -1.0 };
        Board {
            centre: Vec3::Z * (s * self.side_m),
            along: Vec3::X * s,
            out: Vec3::Z * s,
        }
    }
}

/// A rectangle of a car's side: from and to along it, and from and to in height.
#[derive(Clone, Copy)]
struct Panel {
    x: [f32; 2],
    y: [f32; 2],
}

/// Its faces but its ends, underneath too.
const LONG: Faces = Faces {
    ends: false,
    bottom: true,
};

struct Works {
    shape: Shape,
    era: Era,
    cab: bool,
}

impl Works {
    fn car(&self, variant: usize) -> Car {
        let (mut body, mut inside) = (Paint::default(), Paint::default());
        for s in [1.0, -1.0] {
            self.side(&mut body, &mut inside, s);
        }
        self.roof(&mut body);
        self.end(&mut body, 1.0);
        self.end(&mut body, -1.0);
        self.underneath(&mut body);
        self.lettering(&mut body, variant);
        if self.painted_over() {
            self.graffiti(&mut body, variant);
        }
        self.room(&mut inside);
        self.seats(&mut inside);
        let mut ads = Paint::default();
        self.cards(&mut ads, variant);
        let readers = riders::seat(&self.shape, self.cab, variant, self.era);
        let doors = self.shape.doors;
        let leaves = |ways: &[f32]| {
            let mut paint = Paint::default();
            for (&x, &way) in doors.iter().flat_map(|x| ways.iter().map(move |w| (x, w))) {
                self.leaf(&mut paint, x, way);
            }
            paint.mesh()
        };
        Car {
            body: body.mesh(),
            inside: inside.mesh(),
            ads: ads.mesh(),
            papers: readers.papers.mesh(),
            words: readers.words.mesh(),
            covers: readers.covers.mesh(),
            riders: readers.bodies.mesh(),
            heads: readers.heads,
            shut: leaves(&[1.0, -1.0]),
            fore: leaves(&[1.0]),
            aft: leaves(&[-1.0]),
        }
    }

    /// The solid parts of a side: under and over its windows, between them, and over its doors.
    fn panels(&self) -> Vec<Panel> {
        let s = &self.shape;
        let [low, high] = s.window_m;
        let windows = s.windows();
        let mut found = Vec::new();
        for ([a, b], _) in s.spans() {
            let whole = |y| Panel { x: [a, b], y };
            found.extend([whole([FOOT_M, low]), whole([high, EAVE_M])]);
            let mut from = a;
            for [p, q] in windows.iter().filter(|w| w[0] > a && w[1] < b) {
                found.push(Panel {
                    x: [from, *p],
                    y: [low, high],
                });
                from = *q;
            }
            found.push(Panel {
                x: [from, b],
                y: [low, high],
            });
        }
        for d in s.doors {
            let x = [d - s.door_half_m, d + s.door_half_m];
            found.push(Panel {
                x,
                y: [FOOT_M, 0.0],
            });
            found.push(Panel {
                x,
                y: [DOOR_M, EAVE_M],
            });
        }
        found
    }

    /// One side, `s` 1 for the right: its outer face, and the inner one.
    fn side(&self, body: &mut Paint, inside: &mut Paint, s: f32) {
        let shape = &self.shape;
        let out = Vec3::Z * s;
        let (outer, inner) = (shape.side_m * s, (shape.side_m - SKIN_M) * s);
        let changes = shape.changes();
        let face = |paint: &mut Paint, p: Panel, z: f32, colour: Colour, towards: Vec3| {
            let at = |x, y| Vec3::new(x, y, z);
            let [a, b] = p.x;
            let [low, high] = p.y;
            paint.quad(
                [at(a, low), at(b, low), at(b, high), at(a, high)],
                colour,
                towards,
            );
        };
        for panel in self.panels() {
            let [low, high] = panel.y;
            let mut cuts = vec![low];
            cuts.extend(changes.iter().filter(|y| **y > low && **y < high));
            cuts.push(high);
            for w in cuts.windows(2) {
                let mid = (w[0] + w[1]) / 2.0;
                // The lamps are overhead: a side is darker towards its foot.
                let light = 0.74 + 0.2 * (mid / EAVE_M).max(0.0);
                let part = Panel {
                    y: [w[0], w[1]],
                    ..panel
                };
                face(body, part, outer, dim(shape.side_at(mid), light), out);
            }
            if high > 0.0 {
                let part = Panel {
                    y: [low.max(0.0), high.min(2.08)],
                    ..panel
                };
                face(inside, part, inner, dim(shape.wall, 0.9 * INSIDE), -out);
            }
        }
        // The frames round the openings, as deep as the side is thick.
        let mut frame = |[a, b]: [f32; 2], [low, high]: [f32; 2], colour: Colour, sill: bool| {
            let at = |x, y, z| Vec3::new(x, y, z);
            for (x, way) in [(a, Vec3::X), (b, -Vec3::X)] {
                let c = [
                    at(x, low, inner),
                    at(x, low, outer),
                    at(x, high, outer),
                    at(x, high, inner),
                ];
                body.quad(c, dim(colour, 0.8), way);
            }
            for (y, way) in [(low, Vec3::Y), (high, -Vec3::Y)] {
                if y == low && !sill {
                    continue;
                }
                let c = [
                    at(a, y, inner),
                    at(b, y, inner),
                    at(b, y, outer),
                    at(a, y, outer),
                ];
                body.quad(c, dim(colour, if y == low { 1.0 } else { 0.55 }), way);
            }
        };
        let rubber = match shape.finish {
            Finish::Ribbed(..) => rgb(0x2a2d30),
            Finish::Painted => dim(shape.side, 0.7),
        };
        let windows = shape.windows();
        for &w in &windows {
            frame(w, shape.window_m, rubber, true);
        }
        for d in shape.doors {
            let x = [d - shape.door_half_m, d + shape.door_half_m];
            frame(x, [0.0, DOOR_M], rgb(0x6a6d70), true);
        }
        // The bar across each window that its upper part opens on.
        let bar = shape.window_m[1] - 0.2;
        for [a, b] in windows {
            let at = Vec3::new((a + b) / 2.0, bar, (outer + inner) / 2.0);
            let half = Vec3::new((b - a) / 2.0, 0.014, 0.012);
            body.block(at, Vec3::X, half, dim(rubber, 1.1), LONG);
        }
    }

    /// A door leaf of the right side that slides `way` along the car.
    fn leaf(&self, paint: &mut Paint, door: f32, way: f32) {
        let s = &self.shape;
        let wide = s.door_half_m;
        let (near, far) = (door, door + way * wide);
        let (a, b) = (near.min(far), near.max(far));
        let window = [
            [a + 0.12, b - 0.12],
            [s.window_m[0] + 0.05, s.window_m[1] - 0.02],
        ];
        let [[p, q], [low, high]] = window;
        let panels = [
            [a, b, 0.01, low],
            [a, b, high, DOOR_M],
            [a, p, low, high],
            [q, b, low, high],
        ];
        for (z, towards, colour) in [
            (s.side_m - 0.028, Vec3::Z, dim(s.door, 0.86)),
            (
                s.side_m - 0.062,
                -Vec3::Z,
                dim(if s.bulbs { s.wall } else { s.door }, 0.8),
            ),
        ] {
            for [a, b, low, high] in panels {
                let at = |x, y| Vec3::new(x, y, z);
                paint.quad(
                    [at(a, low), at(b, low), at(b, high), at(a, high)],
                    colour,
                    towards,
                );
            }
        }
        // The rubber edge where the two leaves meet.
        let edge = Vec3::new(near + way * 0.012, DOOR_M / 2.0, s.side_m - 0.045);
        let half = Vec3::new(0.013, DOOR_M / 2.0 - 0.01, 0.02);
        paint.block(edge, Vec3::X, half, rgb(0x1a1a1a), STANDING);
    }

    fn roof(&self, body: &mut Paint) {
        let s = &self.shape;
        let half = s.half_m;
        for w in s.roof_line().windows(2) {
            let ([z0, y0], [z1, y1]) = (w[0], w[1]);
            let normal = Vec3::new(0.0, z0 - z1, y1 - y0).normalize();
            // The little windows along the raised middle.
            let monitor = s.clerestory && y1 - y0 > 0.15;
            let light = 0.5 + 0.35 * normal.y;
            for side in [1.0, -1.0] {
                let at = |x, z: f32, y| Vec3::new(x, y, z * side);
                let towards = normal * Vec3::new(1.0, 1.0, side);
                body.quad(
                    [
                        at(-half, z0, y0),
                        at(half, z0, y0),
                        at(half, z1, y1),
                        at(-half, z1, y1),
                    ],
                    dim(s.roof, light),
                    towards,
                );
                if monitor {
                    let count = (2.0 * half / 0.9) as usize;
                    for i in 0..count {
                        let x = -half + (i as f32 + 0.5) * 2.0 * half / count as f32;
                        let (y, z) = ((y0 + y1) / 2.0, (z0 + z1) / 2.0 + 0.012);
                        body.block(
                            at(x, z, y),
                            Vec3::X,
                            Vec3::new(0.27, 0.055, 0.006),
                            dim(rgb(0xffdf9e), 0.8),
                            STANDING,
                        );
                    }
                }
            }
        }
        // Air conditioners, or fans, stand up a little out of it.
        if !s.clerestory {
            for x in [-0.55 * half, 0.55 * half] {
                body.block(
                    Vec3::new(x, 2.62, 0.0),
                    Vec3::X,
                    Vec3::new(1.5, 0.06, 0.62),
                    dim(s.roof, 0.9),
                    STANDING,
                );
            }
        }
    }

    /// The flat end at `s`: 1 ahead, -1 behind.
    fn end(&self, body: &mut Paint, s: f32) {
        let shape = &self.shape;
        let front = self.cab && s > 0.0;
        let x = shape.half_m * s;
        let colour = if front {
            shape.front
        } else {
            dim(shape.side, 0.55)
        };
        let mut outline = vec![[shape.side_m, FOOT_M]];
        outline.extend(shape.roof_line());
        for w in outline.windows(2) {
            let ([z0, y0], [z1, y1]) = (w[0], w[1]);
            let at = |z, y| Vec3::new(x, y, z);
            body.quad(
                [at(-z0, y0), at(z0, y0), at(z1, y1), at(-z1, y1)],
                dim(colour, 0.88),
                Vec3::X * s,
            );
        }
        let board = Board {
            centre: Vec3::X * x,
            along: -Vec3::Z * s,
            out: Vec3::X * s,
        };
        let glass = rgb(0x1d2932);
        let door = if front {
            dim(shape.front, 0.72)
        } else {
            dim(shape.side, 0.42)
        };
        if front {
            self.face(body, &board);
        }
        let modern = front && shape.stock.modern();
        if !modern {
            board.panel(
                body,
                Vec2::new(0.0, 0.93),
                Vec2::new(0.37, 0.93),
                0.02,
                door,
            );
        }
        let pane = if front { glass } else { rgb(0xc9c2a6) };
        board.panel(
            body,
            Vec2::new(0.0, 1.34),
            Vec2::new(0.25, 0.34),
            0.03,
            pane,
        );
        // The buffer across its foot and the coupler.
        let half = Vec3::new(0.05, 0.09, shape.side_m * 0.93);
        body.block(
            Vec3::new(x + 0.05 * s, -0.12, 0.0),
            Vec3::X,
            half,
            rgb(0x3a3b3c),
            ALL,
        );
        body.block(
            Vec3::new(x + 0.08 * s, -0.42, 0.0),
            Vec3::X,
            Vec3::new(0.16, 0.1, 0.13),
            rgb(0x2b2b2b),
            ALL,
        );
    }

    /// The driver's side of a cab.
    fn face(&self, body: &mut Paint, board: &Board) {
        let s = &self.shape;
        let glass = rgb(0x22303b);
        let wide = s.side_m;
        if let Some((low, high, colour)) = s.band
            && s.stock != Stock::R211
        {
            let at = Vec2::new(0.0, (low + high) / 2.0);
            board.panel(
                body,
                at,
                Vec2::new(wide, (high - low) / 2.0),
                0.012,
                dim(colour, 0.88),
            );
        }
        let masked = s.stock.modern();
        if let Some(mask) = s.mask.filter(|_| masked) {
            board.panel(
                body,
                Vec2::new(0.0, 1.49),
                Vec2::new(wide * 0.985, 0.66),
                0.012,
                mask,
            );
        }
        for side in [-1.0, 1.0] {
            let at = Vec2::new(side * (wide * 0.5 + 0.21), 1.34);
            let half = Vec2::new(wide * 0.5 - 0.29, 0.34);
            let rim = dim(s.front, if masked { 0.1 } else { 0.5 });
            board.panel(body, at, half + Vec2::splat(0.035), 0.02, rim);
            board.panel(body, at, half, 0.028, glass);
            // The sky of the station's lamps in the glass.
            let gleam = [(-0.6, -1.0), (-0.1, -1.0), (0.5, 1.0), (0.0, 1.0)]
                .map(|(x, y)| board.at(at + half * Vec2::new(x, y), 0.03));
            body.quad(gleam, dim(glass, 1.7), board.out);
            // The lamps' housing.
            board.panel(
                body,
                Vec2::new(side * 0.8, 0.3),
                Vec2::new(0.24, 0.12),
                0.03,
                rgb(0x26282a),
            );
        }
        match s.stock {
            Stock::R211 => {
                for (y, high) in [(0.76, 0.03), (0.68, 0.015)] {
                    board.panel(
                        body,
                        Vec2::new(0.0, y),
                        Vec2::new(wide * 0.985, high),
                        0.014,
                        rgb(0xf2b92e),
                    );
                }
            }
            Stock::R142 => {
                board.panel(
                    body,
                    Vec2::new(0.0, 0.62),
                    Vec2::new(wide * 0.985, 0.05),
                    0.014,
                    rgb(0xc62a2f),
                );
            }
            Stock::R32 => {
                // The ribs run round the front too, and the doors' blue.
                for i in 0..7 {
                    board.panel(
                        body,
                        Vec2::new(0.0, 0.42 + 0.07 * i as f32),
                        Vec2::new(wide * 0.97, 0.014),
                        0.013,
                        dim(s.front, 0.6),
                    );
                }
            }
            _ => {}
        }
    }

    /// The trucks with their wheels, and the boxes between them.
    fn underneath(&self, body: &mut Paint) {
        let s = &self.shape;
        let dark = rgb(0x34322f);
        let long = s.stock.length_m() as f32;
        let floor = Vec3::new(s.half_m, 0.05, s.side_m - 0.02);
        body.block(
            Vec3::Y * (FOOT_M + 0.05),
            Vec3::X,
            floor,
            dim(dark, 0.6),
            LONG,
        );
        const WHEEL_M: f32 = 0.43;
        let rail = -(FLOOR_M as f32);
        for truck in [-0.33 * long, 0.33 * long] {
            for z in [-0.98, 0.98] {
                let at = Vec3::new(truck, rail + WHEEL_M + 0.02, z);
                body.block(at, Vec3::X, Vec3::new(1.35, 0.1, 0.05), dim(dark, 1.1), ALL);
            }
            for axle in [-0.98, 0.98] {
                let at = Vec3::new(truck + axle, rail + WHEEL_M, 0.0);
                for side in [-1.0, 1.0] {
                    let (a, b) = (0.7 * side, 0.83 * side);
                    let [a, b] = [a, b].map(|z| at + Vec3::Z * z);
                    body.bar(a, b, [WHEEL_M; 2], 14, rgb(0x6f6c68));
                    let board = Board {
                        centre: b,
                        along: Vec3::X * side,
                        out: Vec3::Z * side,
                    };
                    disc(body, &board, Vec2::ZERO, WHEEL_M, 0.0, rgb(0x4b4946));
                    disc(body, &board, Vec2::ZERO, 0.13, 0.1, rgb(0x5d5a56));
                }
            }
        }
        for (i, x) in [-0.16, -0.02, 0.13].into_iter().enumerate() {
            let half = Vec3::new([0.95, 0.6, 0.8][i], 0.22, 0.3);
            for z in [-0.85, 0.85] {
                body.block(
                    Vec3::new(x * long, FOOT_M - 0.22, z),
                    Vec3::X,
                    half,
                    dim(dark, [0.9, 1.2, 1.0][i]),
                    ALL,
                );
            }
        }
    }

    /// The names, numbers and flags on the sides.
    fn lettering(&self, body: &mut Paint, variant: usize) {
        let s = &self.shape;
        let number = (s.number + 37 * variant as u32).to_string();
        let spans = s.spans();
        for right in [false, true] {
            let board = s.side_board(right);
            for k in [1, spans.len() - 2] {
                let [a, b] = spans[k].0;
                let mid = (a + b) / 2.0;
                if !s.words.is_empty() {
                    board.write(body, s.words, Vec2::new(mid, 1.93), 0.13, 0.006, s.ink);
                }
                // Clear of the ribs, where the side has any.
                let (y, height) = match s.finish {
                    Finish::Ribbed(..) => (0.853, 0.075),
                    Finish::Painted => (0.62, 0.1),
                };
                board.write(body, &number, Vec2::new(mid, y), height, 0.008, s.ink);
            }
            if s.flag || (s.stock == Stock::R32 && self.era.year >= CalendarYear(1984)) {
                let [a, b] = spans[0].0;
                flag(body, &board, Vec2::new((a + b) / 2.0 - 0.1, 0.6));
                let [a, b] = spans[spans.len() - 1].0;
                flag(body, &board, Vec2::new((a + b) / 2.0 + 0.1, 0.6));
            }
        }
    }

    /// Whether the cars go about covered in the writers' names, as they did until the last was
    /// cleaned in 1989.
    fn painted_over(&self) -> bool {
        let y = self.era.year;
        matches!(self.shape.stock, Stock::R36 | Stock::R32)
            && (CalendarYear(1971)..=CalendarYear(1988)).contains(&y)
    }

    /// Names in fat letters over the windows' foot, with a dark edge, and quick ones about them.
    fn graffiti(&self, body: &mut Paint, variant: usize) {
        const NAMES: [&str; 8] = [
            "BUZZ", "MUSCA", "ZIZZ", "DRONE", "SIXLEGS", "MAGGOT", "WINGZ", "BLUEBOTL",
        ];
        const TAGS: [&str; 8] = [
            "FLY 174", "BUZZ 2", "ZED 138", "GNAT", "KID FLY", "TSE 167", "MIDGE 1", "ROACH",
        ];
        const PAINTS: [u32; 7] = [
            0xe23b7a, 0xf2b21e, 0x38a7e0, 0x6fc044, 0xf0642c, 0x9a57c8, 0xf4f0e4,
        ];
        let s = &self.shape;
        for (side, right) in [false, true].into_iter().enumerate() {
            let board = s.side_board(right);
            for (i, ([a, b], _)) in s.spans().into_iter().enumerate() {
                let k = variant * 5 + side * 3 + i * 2;
                let mid = (a + b) / 2.0;
                let ink = |n: usize| rgb(PAINTS[(k + n) % PAINTS.len()]);
                let name = NAMES[k % NAMES.len()];
                let height = (0.62f32).min((b - a) * 0.92 / letters::width(name, 1.0));
                if height > 0.3 {
                    let at = Vec2::new(mid, 0.42);
                    let cloud = Vec2::new(letters::width(name, height) / 2.0 + 0.1, 0.4);
                    for (dx, dy, n) in [(-0.1, 0.04, 2), (0.12, -0.05, 3)] {
                        let at = at + Vec2::new(dx, dy);
                        blob(body, &board, at, cloud, 0.004 + 0.002 * n as f32, ink(n));
                    }
                    board.write(
                        body,
                        name,
                        at + Vec2::new(0.035, -0.035),
                        height,
                        0.013,
                        rgb(BLACK),
                    );
                    board.write(body, name, at, height, 0.017, ink(0));
                }
                for (n, (dx, y)) in [(-0.32, 1.86), (0.3, 1.98)].into_iter().enumerate() {
                    let tag = TAGS[(k + 3 * n) % TAGS.len()];
                    if b - a > 1.6 {
                        let at = Vec2::new(mid + dx * (b - a), y);
                        board.write(body, tag, at, 0.13, 0.02, dim(rgb(BLACK), 1.0));
                    }
                }
            }
            // Over the doors' heads as well.
            for (i, d) in s.doors.iter().enumerate() {
                let tag = TAGS[(variant * 3 + side + i * 5) % TAGS.len()];
                board.write(body, tag, Vec2::new(*d, 2.03), 0.11, 0.01, rgb(0x20308a));
            }
        }
    }

    /// Floor, ceiling, ends and lamps.
    fn room(&self, inside: &mut Paint) {
        let s = &self.shape;
        let half = s.half_m - 0.06;
        let w = s.side_m - SKIN_M;
        let at = |x, y, z| Vec3::new(x, y, z);
        inside.quad(
            [
                at(-half, 0.0, -s.side_m),
                at(half, 0.0, -s.side_m),
                at(half, 0.0, s.side_m),
                at(-half, 0.0, s.side_m),
            ],
            dim(s.floor, 0.85 * INSIDE),
            Vec3::Y,
        );
        // A worn path down the middle, and the treads at the doors.
        inside.quad(
            [
                at(-half, 0.004, -0.42),
                at(half, 0.004, -0.42),
                at(half, 0.004, 0.42),
                at(-half, 0.004, 0.42),
            ],
            dim(s.floor, 1.1 * INSIDE),
            Vec3::Y,
        );
        for d in s.doors {
            for z in [-1.0, 1.0] {
                let (p, q) = (d - s.door_half_m, d + s.door_half_m);
                inside.quad(
                    [
                        at(p, 0.007, z * (w - 0.28)),
                        at(q, 0.007, z * (w - 0.28)),
                        at(q, 0.007, z * s.side_m),
                        at(p, 0.007, z * s.side_m),
                    ],
                    rgb(if s.stock.modern() { 0xd9b23a } else { 0x8a8a86 }),
                    Vec3::Y,
                );
            }
        }
        let ceiling = dim(rgb(0xf0ede2), 0.86 * INSIDE);
        let line = s.ceiling_line();
        for pair in line.windows(2) {
            let ([z0, y0], [z1, y1]) = (pair[0], pair[1]);
            for side in [1.0, -1.0] {
                let down = Vec3::new(0.0, -(z0 - z1), -(y1 - y0) * side);
                inside.quad(
                    [
                        at(-half, y0, z0 * side),
                        at(half, y0, z0 * side),
                        at(half, y1, z1 * side),
                        at(-half, y1, z1 * side),
                    ],
                    ceiling,
                    down.normalize(),
                );
            }
        }
        // The ends, with the door to the next car; before the driver's a wall.
        for end in [-1.0, 1.0] {
            let cab = self.cab && end > 0.0;
            let x = if cab { half - 1.45 } else { half * end };
            let mut outline = vec![[w, 0.0]];
            outline.extend(line.iter());
            for pair in outline.windows(2) {
                let ([z0, y0], [z1, y1]) = (pair[0], pair[1]);
                inside.quad(
                    [at(x, y0, -z0), at(x, y0, z0), at(x, y1, z1), at(x, y1, -z1)],
                    dim(s.wall, 0.82 * INSIDE),
                    -Vec3::X * end,
                );
            }
            let board = Board {
                centre: at(x, 0.0, 0.0),
                along: Vec3::Z * end,
                out: -Vec3::X * end,
            };
            board.panel(
                inside,
                Vec2::new(0.0, 0.95),
                Vec2::new(0.36, 0.95),
                0.01,
                dim(s.wall, 0.62),
            );
            board.panel(
                inside,
                Vec2::new(0.0, 1.36),
                Vec2::new(0.24, 0.32),
                0.016,
                rgb(0x26303a),
            );
        }
        self.lamps(inside, half);
    }

    fn lamps(&self, inside: &mut Paint, half: f32) {
        let s = &self.shape;
        if s.bulbs {
            let y = if s.clerestory { 2.36 } else { 2.2 };
            let count = (2.0 * half / 1.45) as usize;
            for i in 0..count {
                let x = -half + (i as f32 + 0.5) * 2.0 * half / count as f32;
                for z in [-0.72, 0.72] {
                    let z = if s.clerestory { z } else { z * 0.55 };
                    let at = Vec3::new(x, y - 0.12, z);
                    riders::oval(
                        inside,
                        at,
                        Vec3::splat(0.055),
                        [4, 7],
                        dim(rgb(0xffe2a6), 1.8),
                    );
                    inside.bar(
                        at + Vec3::Y * 0.05,
                        at + Vec3::Y * 0.14,
                        [0.03, 0.05],
                        6,
                        rgb(0xb59a5a),
                    );
                }
            }
            return;
        }
        let end = if self.cab { half - 1.6 } else { half - 0.2 };
        for z in [-0.78, 0.78] {
            let mut x = 0.2 - half;
            while x + 1.2 < end {
                inside.block(
                    Vec3::new(x + 0.58, 2.2, z),
                    Vec3::X,
                    Vec3::new(0.56, 0.02, 0.07),
                    dim(rgb(0xf6fbff), 1.7),
                    ALL,
                );
                x += 1.2;
            }
        }
    }

    /// The advertisements over the windows.
    fn cards(&self, ads: &mut Paint, variant: usize) {
        let s = &self.shape;
        let w = s.side_m - SKIN_M;
        let mut n = variant * 11;
        let (low, high) = (s.window_m[1] + 0.05, 2.05);
        let y = (low + high) / 2.0;
        for side in [1.0, -1.0] {
            let board = Board {
                centre: Vec3::Z * (w * side),
                along: -Vec3::X * side,
                out: -Vec3::Z * side,
            };
            for (k, ([a, b], _)) in s.spans().into_iter().enumerate() {
                if self.cab && k == s.doors.len() {
                    continue;
                }
                let count = ((b - a) / 0.66) as usize;
                for i in 0..count {
                    let x = a + (i as f32 + 0.5) * (b - a) / count as f32;
                    let at = Vec2::new(-x * side, y);
                    let half = Vec2::new(0.29, (high - low) / 2.0);
                    posters::print(ads, &board, (at, half), 0.008, n, INSIDE);
                    n += 1;
                }
            }
        }
    }

    /// Benches along the sides, and what there is to hold on to.
    fn seats(&self, inside: &mut Paint) {
        let s = &self.shape;
        let w = s.side_m - SKIN_M;
        let metal = rgb(0xc9ccce);
        for side in [1.0, -1.0] {
            for [a, b] in s.benches(self.cab) {
                let mid = (a + b) / 2.0;
                let half = (b - a) / 2.0;
                let z = |from_wall: f32| (w - from_wall) * side;
                inside.block(
                    Vec3::new(mid, 0.18, z(0.2)),
                    Vec3::X,
                    Vec3::new(half, 0.18, 0.16),
                    dim(s.wall, 0.5),
                    STANDING,
                );
                let count = ((b - a) / riders::SEAT_M).round();
                for i in 0..count as usize {
                    let x = a + (i as f32 + 0.5) * (b - a) / count;
                    let wide = half / count - 0.012;
                    let colour = s.seats[i % 2];
                    inside.block(
                        Vec3::new(x, riders::SEAT_HIGH_M - 0.04, z(0.25)),
                        Vec3::X,
                        Vec3::new(wide, 0.04, 0.22),
                        colour,
                        ALL,
                    );
                    inside.block(
                        Vec3::new(x, 0.68, z(0.03)),
                        Vec3::X,
                        Vec3::new(wide, 0.2, 0.025),
                        dim(colour, 0.92),
                        STANDING,
                    );
                }
                let pole_top = ceiling_height_at(&s.ceiling_line(), z(0.45).abs());
                for x in [a - 0.03, b + 0.03] {
                    let foot = Vec3::new(x, 0.0, z(0.45));
                    let turn = foot.with_y(0.9);
                    inside.bar(foot, foot.with_y(pole_top), [0.017; 2], 6, metal);
                    inside.bar(turn, turn.with_z(z(0.0)), [0.014; 2], 5, metal);
                }
                // A rail over the seats, with straps on it in the old cars.
                let y = if s.bulbs { 2.02 } else { 1.94 };
                let rail = |x| Vec3::new(x, y, z(0.45));
                inside.bar(rail(a - 0.03), rail(b + 0.03), [0.014; 2], 5, metal);
                let count = ((b - a) / 0.42) as usize;
                for i in (0..count).filter(|_| s.bulbs) {
                    let x = a + (i as f32 + 0.5) * (b - a) / count as f32;
                    inside.block(
                        rail(x) - Vec3::Y * 0.12,
                        Vec3::X,
                        Vec3::new(0.012, 0.12, 0.006),
                        dim(metal, 0.7),
                        STANDING,
                    );
                    inside.block(
                        rail(x) - Vec3::Y * 0.26,
                        Vec3::X,
                        Vec3::new(0.055, 0.02, 0.012),
                        rgb(0xe9e4d4),
                        ALL,
                    );
                }
            }
        }
        // Poles down the middle.
        if !s.bulbs {
            for ([a, b], ends) in s.spans() {
                if ends == [true; 2] {
                    let foot = Vec3::new((a + b) / 2.0, 0.0, 0.0);
                    inside.bar(foot, foot.with_y(2.27), [0.018; 2], 6, metal);
                }
            }
        }
    }
}

/// Linearly interpolates the ceiling height of a car's cross-section at `abs_z` from the centre.
fn ceiling_height_at(line: &[[f32; 2]], abs_z: f32) -> f32 {
    for pair in line.windows(2) {
        let ([z0, y0], [z1, y1]) = (pair[0], pair[1]);
        let (lo, hi) = (z0.min(z1), z0.max(z1));
        if (lo..=hi).contains(&abs_z) && (z1 - z0).abs() > 1e-5 {
            let t = (abs_z - z0) / (z1 - z0);
            return y0 + (y1 - y0) * t;
        }
    }
    line.last().map_or(2.2, |p| p[1])
}

/// A patch of sprayed paint with a ragged round edge.
fn blob(paint: &mut Paint, board: &Board, at: Vec2, half: Vec2, out: f32, colour: Colour) {
    const SIDES: usize = 16;
    let point = |i: usize| {
        let (s, c) = ((i % SIDES) as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        let ragged = 0.9 + 0.1 * ((i % SIDES * 7) % 3) as f32;
        let p = Vec2::new(
            c.abs().powf(0.5) * c.signum(),
            s.abs().powf(0.6) * s.signum(),
        );
        board.at(at + half * p * ragged, out)
    };
    for i in 0..SIDES {
        paint.face(
            &[board.at(at, out), point(i), point(i + 1)].map(|p| (p, colour, Vec2::ZERO)),
            board.out,
        );
    }
}

fn flag(paint: &mut Paint, board: &Board, at: Vec2) {
    let half = Vec2::new(0.15, 0.085);
    for i in 0..7 {
        let colour = if i % 2 == 0 {
            rgb(0xb3202c)
        } else {
            rgb(0xf4f2ee)
        };
        let high = half.y / 7.0;
        let y = at.y + half.y - (2 * i + 1) as f32 * high;
        board.panel(
            paint,
            Vec2::new(at.x, y),
            Vec2::new(half.x, high),
            0.01,
            colour,
        );
    }
    let canton = Vec2::new(half.x * 0.42, half.y * 4.0 / 7.0);
    let corner = at + Vec2::new(-half.x + canton.x, half.y - canton.y);
    board.panel(paint, corner, canton, 0.014, rgb(0x1f2f63));
}
