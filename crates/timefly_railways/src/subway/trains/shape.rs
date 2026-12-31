//! What tells one kind of car from another: its size, its doors and windows, and its paint.
//!
//! The lengths, widths, door counts and colours are the cars' own; the exact places of the doors
//! and windows, the seats' colours and the shades are Claude's from photographs of each kind.

use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::subway::City;
use timefly_core::transport::subway::trains::Stock;

use super::super::paint::{Colour, dim, rgb};

/// Heights over a car's floor (m): the foot of its sides, its doors' tops, and where the sides
/// end and the roof begins.
pub const FOOT_M: f32 = -0.2;
pub const DOOR_M: f32 = 1.93;
pub const EAVE_M: f32 = 2.13;
/// The thickness (m) of its sides, which the doors slide into.
pub const SKIN_M: f32 = 0.09;

/// How the outside of a car is finished.
#[derive(Clone, Copy, PartialEq)]
pub enum Finish {
    Painted,
    /// Bare steel with ribs along it between these heights.
    Ribbed(f32, f32),
}

/// A kind of car.
#[derive(Clone, Copy)]
pub struct Shape {
    pub stock: Stock,
    /// Half its body's length and width.
    pub half_m: f32,
    pub side_m: f32,
    /// Its double doors' middles, and half the width of each.
    pub doors: &'static [f32],
    pub door_half_m: f32,
    /// Its windows' heights, and about how wide each is.
    pub window_m: [f32; 2],
    pub pane_m: f32,
    /// A raised middle to its roof with little windows, as railway carriages had.
    pub clerestory: bool,
    pub finish: Finish,
    pub side: Colour,
    /// A band of another colour round it: its heights.
    pub band: Option<(f32, f32, Colour)>,
    pub roof: Colour,
    pub door: Colour,
    /// The front's colour, and that of a mask round its windows.
    pub front: Colour,
    pub mask: Option<Colour>,
    /// What is lettered over its windows, and the ink of that and its number.
    pub words: &'static str,
    pub ink: Colour,
    pub number: u32,
    /// Inside: the walls, the floor and the seats, in turn.
    pub wall: Colour,
    pub floor: Colour,
    pub seats: [Colour; 2],
    /// Lit by bulbs, with straps to hold on to; else by tubes.
    pub bulbs: bool,
    /// A small flag on its sides.
    pub flag: bool,
}

const NUMBERED: &[f32] = &[-4.9, 0.0, 4.9];
const LETTERED: &[f32] = &[-6.75, -2.25, 2.25, 6.75];
const BEIJING: &[f32] = &[-7.0, -2.33, 2.33, 7.0];
const SHANGHAI: &[f32] = &[-9.2, -4.6, 0.0, 4.6, 9.2];
const SEOUL: &[f32] = &[-7.2, -2.4, 2.4, 7.2];
const PARIS: &[f32] = &[-5.4, -1.8, 1.8, 5.4];
/// The white of Paris's cars since 1992, and the green stripe it came with.
const WHITE: u32 = 0xec_ef_ea;
const JADE: u32 = 0x4f_b3_9b;

impl Shape {
    pub fn of(stock: Stock) -> Self {
        let steel = rgb(0xb4b8bb);
        let numbered = Self {
            stock,
            half_m: 7.6,
            side_m: 1.34,
            doors: NUMBERED,
            door_half_m: 0.63,
            window_m: [0.9, 1.7],
            pane_m: 1.15,
            clerestory: false,
            finish: Finish::Painted,
            side: rgb(0x1f3a2c),
            band: None,
            roof: rgb(0x5a5c5c),
            door: rgb(0x24412f),
            front: rgb(0x1f3a2c),
            mask: None,
            words: "",
            ink: rgb(0xd9b45a),
            number: 0,
            wall: rgb(0xd9d2bd),
            floor: rgb(0x6d625a),
            seats: [rgb(0x9b7a45); 2],
            bulbs: false,
            flag: false,
        };
        let lettered = Self {
            half_m: 9.0,
            side_m: 1.49,
            doors: LETTERED,
            pane_m: 1.0,
            ..numbered
        };
        let beijing = Self {
            half_m: 9.45,
            doors: BEIJING,
            door_half_m: 0.65,
            pane_m: 1.3,
            ..numbered
        };
        // Narrower than any of the others.
        let paris = Self {
            half_m: 7.2,
            side_m: 1.17,
            doors: PARIS,
            door_half_m: 0.62,
            pane_m: 0.95,
            words: "",
            ..numbered
        };
        // What Asia's new ones have in common: bare metal and a dark front.
        let today = Self {
            side: rgb(0xc6cacd),
            door: rgb(0xced2d4),
            front: rgb(0xe2e4e5),
            mask: Some(rgb(0x121416)),
            roof: rgb(0x93979a),
            ink: rgb(0x20252b),
            wall: rgb(0xeeefee),
            floor: rgb(0x5a5f66),
            seats: [rgb(0x5a93b8), rgb(0x5288ab)],
            window_m: [0.82, 1.72],
            ..beijing
        };
        let seoul = Self {
            half_m: 9.7,
            side_m: 1.5,
            doors: SEOUL,
            side: rgb(0xede7d3),
            door: rgb(0xe3ddc9),
            front: rgb(0xede7d3),
            roof: rgb(0x8f918c),
            ink: rgb(0x33363a),
            number: 2118,
            wall: rgb(0xe4e0d0),
            floor: rgb(0x6a6358),
            seats: [rgb(0x3f7a5a), rgb(0x39704f)],
            ..beijing
        };
        match stock {
            Stock::LowV => Self {
                clerestory: true,
                words: "INTERBOROUGH",
                number: 5466,
                bulbs: true,
                door_half_m: 0.6,
                pane_m: 0.72,
                roof: rgb(0x2b2d2c),
                ..numbered
            },
            Stock::R36 => Self {
                side: rgb(0xc3c6c8),
                band: Some((0.9, 1.7, rgb(0x2458a6))),
                door: rgb(0xb7bbbe),
                front: rgb(0xc3c6c8),
                mask: Some(rgb(0x2458a6)),
                ink: rgb(0x1c1c1c),
                number: 9558,
                wall: rgb(0xb9cdc9),
                floor: rgb(0x4b4742),
                seats: [rgb(0x5b7d8c), rgb(0x55758a)],
                ..numbered
            },
            Stock::Redbird => Self {
                side: rgb(0x8e2420),
                door: rgb(0x8a231f),
                front: rgb(0x8e2420),
                roof: rgb(0x9a9c9c),
                ink: rgb(0xf0ece2),
                number: 9306,
                wall: rgb(0xd7d2c4),
                floor: rgb(0x3c3a39),
                seats: [rgb(0xb5564a), rgb(0xa84f45)],
                flag: true,
                ..numbered
            },
            Stock::R142 => Self {
                side: steel,
                finish: Finish::Ribbed(0.08, 0.8),
                door: rgb(0xc2c6c8),
                front: rgb(0xb4b8bb),
                mask: Some(rgb(0x121416)),
                roof: rgb(0x8d9193),
                ink: rgb(0x20252b),
                number: 6687,
                wall: rgb(0xe4e4df),
                floor: rgb(0x35373b),
                seats: [rgb(0x7f8fc4), rgb(0x7384ba)],
                flag: true,
                ..numbered
            },
            Stock::Standard => Self {
                half_m: 10.0,
                side_m: 1.49,
                doors: &[-6.2, 0.0, 6.2],
                pane_m: 0.76,
                side: rgb(0x3a2f22),
                door: rgb(0x43372a),
                front: rgb(0x3a2f22),
                roof: rgb(0x33302c),
                ink: rgb(0xd9b45a),
                number: 2390,
                bulbs: true,
                floor: rgb(0x7b4a3a),
                ..numbered
            },
            Stock::R9 => Self {
                clerestory: true,
                side: rgb(0x2c3f33),
                door: rgb(0x32463a),
                front: rgb(0x2c3f33),
                roof: rgb(0x3a3c3b),
                words: "CITY OF NEW YORK",
                number: 1802,
                bulbs: true,
                floor: rgb(0x7a3a2f),
                seats: [rgb(0xa07c43); 2],
                pane_m: 0.85,
                ..lettered
            },
            Stock::R32 => Self {
                side: rgb(0xaeb3b6),
                finish: Finish::Ribbed(-0.15, 0.82),
                door: rgb(0xa9c4d6),
                front: rgb(0xaeb3b6),
                roof: rgb(0x7e8284),
                ink: rgb(0x22262a),
                number: 3408,
                wall: rgb(0xd3d8d4),
                floor: rgb(0x47433f),
                seats: [rgb(0x8d9aa0), rgb(0xc56a34)],
                ..lettered
            },
            Stock::R160 => Self {
                side: steel,
                finish: Finish::Ribbed(0.05, 0.42),
                door: rgb(0xc4c8ca),
                mask: Some(rgb(0x121416)),
                front: rgb(0xb4b8bb),
                roof: rgb(0x8d9193),
                ink: rgb(0x20252b),
                number: 8713,
                wall: rgb(0xe6e7e4),
                floor: rgb(0x3a3c40),
                seats: [rgb(0x7fb2dd), rgb(0x739fce)],
                flag: true,
                ..lettered
            },
            Stock::R211 => Self {
                side: rgb(0xc0c4c7),
                band: Some((-0.2, 0.04, rgb(0x14499c))),
                door: rgb(0xc9cdcf),
                door_half_m: 0.72,
                front: rgb(0x14499c),
                mask: Some(rgb(0x0f1114)),
                roof: rgb(0x8d9193),
                ink: rgb(0x20252b),
                number: 4064,
                wall: rgb(0xebecea),
                floor: rgb(0x3b4048),
                seats: [rgb(0x2f62b8), rgb(0xe0b43a)],
                flag: true,
                ..lettered
            },
            Stock::Changchun => Self {
                side: rgb(0xe9e7dd),
                door: rgb(0xdedcd1),
                front: rgb(0xe9e7dd),
                roof: rgb(0x8b8d8a),
                ink: rgb(0x33363a),
                number: 303,
                wall: rgb(0xd5dccb),
                floor: rgb(0x6a5a48),
                seats: [rgb(0x7a4a2e), rgb(0x70432a)],
                ..beijing
            },
            Stock::BeijingB => Self {
                side: rgb(0xc3c7ca),
                door: rgb(0xccd0d2),
                front: rgb(0xd9dcde),
                mask: Some(rgb(0x121416)),
                roof: rgb(0x93979a),
                ink: rgb(0x20252b),
                number: 10_021,
                wall: rgb(0xebecea),
                floor: rgb(0x55595e),
                seats: [rgb(0x6d9fc6), rgb(0x6595bb)],
                window_m: [0.82, 1.72],
                ..beijing
            },
            Stock::ShanghaiA => Self {
                half_m: 11.45,
                side_m: 1.46,
                doors: SHANGHAI,
                pane_m: 1.2,
                number: 14_071,
                ..today
            },
            Stock::ShanghaiC => Self {
                side_m: 1.26,
                number: 8014,
                ..today
            },
            Stock::SeoulFirst => Self {
                side: rgb(0xa8322c),
                band: Some((0.84, 1.76, rgb(0xefe9d8))),
                door: rgb(0xa8322c),
                front: rgb(0xa8322c),
                number: 1001,
                seats: [rgb(0x9c2f38), rgb(0x8f2a33)],
                ..seoul
            },
            Stock::SeoulOld => seoul,
            Stock::SeoulNew => Self {
                half_m: 9.7,
                side_m: 1.5,
                doors: SEOUL,
                number: 2061,
                seats: [rgb(0x6f7f94), rgb(0xc27a94)],
                ..today
            },
            Stock::SeoulLight => Self {
                half_m: 6.7,
                side_m: 1.26,
                doors: &[-3.4, 3.4],
                number: 126,
                ..today
            },
            Stock::Teak => Self {
                half_m: 4.74,
                doors: &[-2.75, 2.75],
                door_half_m: 0.5,
                pane_m: 0.7,
                side: rgb(0x7a4a26),
                door: rgb(0x83502a),
                front: rgb(0x6e4222),
                roof: rgb(0xc9c3b0),
                ink: rgb(0xe3c978),
                number: 27,
                wall: rgb(0xb98d56),
                floor: rgb(0x6b5138),
                seats: [rgb(0x9b6b3a); 2],
                bulbs: true,
                ..paris
            },
            Stock::Sprague => Self {
                half_m: 6.86,
                doors: &[-5.1, -1.7, 1.7, 5.1],
                door_half_m: 0.52,
                pane_m: 0.8,
                side: rgb(0x3f6b4c),
                door: rgb(0x47755a),
                front: rgb(0x3f6b4c),
                roof: rgb(0x8f918c),
                ink: rgb(0xe6d9a8),
                number: 1057,
                wall: rgb(0xe3dcc4),
                floor: rgb(0x6d5a48),
                seats: [rgb(0xa8763f); 2],
                bulbs: true,
                ..paris
            },
            Stock::Mf67 | Stock::Mp59 => Self {
                side: rgb(0x2b549c),
                // The ones on tyres were two blues.
                band: (stock == Stock::Mp59).then(|| (0.86, 1.74, rgb(0x8fb3d2))),
                door: rgb(0x3563ab),
                front: rgb(0x2b549c),
                roof: rgb(0x8d9396),
                ink: rgb(0xf0f2ee),
                number: if stock == Stock::Mf67 { 10_045 } else { 6012 },
                wall: rgb(0xe2e4dc),
                floor: rgb(0x5a5750),
                seats: [rgb(0x3f6f9c), rgb(0x3f6f9c)],
                ..paris
            },
            Stock::Mf77 => Self {
                side: rgb(0xe4e8e6),
                band: Some((-0.2, 0.42, rgb(0x2b62a0))),
                door: rgb(0xe4e8e6),
                front: rgb(0xe4e8e6),
                mask: Some(rgb(0x1a2430)),
                roof: rgb(0xb4babb),
                ink: rgb(0x22466e),
                number: 30_118,
                wall: rgb(0xe8e6da),
                floor: rgb(0x56524c),
                seats: [rgb(0xb5683a), rgb(0xa85d33)],
                ..paris
            },
            Stock::Mp14 => Self {
                doors: &[-4.85, 0.0, 4.85],
                door_half_m: 0.8,
                pane_m: 1.2,
                side: rgb(WHITE),
                band: Some((0.0, 0.34, rgb(JADE))),
                door: rgb(0xdfe4e1),
                front: rgb(WHITE),
                mask: Some(rgb(0x10161c)),
                roof: rgb(0xc4cac9),
                ink: rgb(0x20303c),
                number: 1406,
                wall: rgb(0xeeeeea),
                floor: rgb(0x4a4e54),
                seats: [rgb(0x3f7fa8), rgb(0x5aa58f)],
                window_m: [0.82, 1.72],
                ..paris
            },
        }
    }

    /// The city whose trains these are.
    pub fn city(&self) -> City {
        match self.stock {
            Stock::Changchun | Stock::BeijingB => City::Beijing,
            Stock::ShanghaiA | Stock::ShanghaiC => City::Shanghai,
            Stock::SeoulFirst | Stock::SeoulOld | Stock::SeoulNew | Stock::SeoulLight => {
                City::Seoul
            }
            Stock::Teak
            | Stock::Sprague
            | Stock::Mf67
            | Stock::Mp59
            | Stock::Mf77
            | Stock::Mp14 => City::Paris,
            _ => City::NewYork,
        }
    }

    /// The same car as it was painted in `year`: Paris's blue ones have been white since 1992.
    pub fn painted_in(self, year: CalendarYear) -> Self {
        match self.stock {
            Stock::Mf67 | Stock::Mp59 | Stock::Mf77 if year >= CalendarYear(1992) => Self {
                side: rgb(WHITE),
                band: Some((0.02, 0.3, rgb(JADE))),
                door: rgb(WHITE),
                front: rgb(WHITE),
                roof: rgb(0xb9bfbd),
                ink: rgb(0x2c5a7a),
                ..self
            },
            _ => self,
        }
    }

    /// The same car for those who paid more: in Paris's older trains it was red, among green ones.
    /// None was left when first class ended in 1991.
    pub fn first_class(self) -> Self {
        match self.stock {
            Stock::Sprague => Self {
                side: rgb(0x9c2f2b),
                door: rgb(0xa83a33),
                front: rgb(0x9c2f2b),
                seats: [rgb(0x7a2430); 2],
                ..self
            },
            _ => self,
        }
    }

    /// The stretches of a side between its doors, each with whether a door is at either end.
    pub fn spans(&self) -> Vec<([f32; 2], [bool; 2])> {
        let n = self.doors.len();
        (0..=n)
            .map(|i| {
                let from = i
                    .checked_sub(1)
                    .map_or(-self.half_m, |k| self.doors[k] + self.door_half_m);
                let to = self
                    .doors
                    .get(i)
                    .map_or(self.half_m, |d| d - self.door_half_m);
                ([from, to], [i > 0, i < n])
            })
            .collect()
    }

    /// The windows of a side, each from and to. Beside a door is the wall it slides into.
    pub fn windows(&self) -> Vec<[f32; 2]> {
        const POST_M: f32 = 0.12;
        let mut found = Vec::new();
        for ([a, b], doors) in self.spans() {
            let room = |door| if door { self.door_half_m + 0.08 } else { 0.3 };
            let (a, b) = (a + room(doors[0]), b - room(doors[1]));
            let count = ((b - a + POST_M) / (self.pane_m + POST_M)).round();
            if b - a < 0.4 {
                continue;
            }
            let count = count.max(1.0);
            let step = (b - a + POST_M) / count;
            found.extend((0..count as usize).map(|i| {
                let from = a + i as f32 * step;
                [from, from + step - POST_M]
            }));
        }
        found
    }

    /// The benches along a side, each from and to.
    pub fn benches(&self, cab: bool) -> Vec<[f32; 2]> {
        let spans = self.spans();
        let last = spans.len() - 1;
        let own = spans.into_iter().enumerate();
        own.filter(|(i, _)| !(cab && *i == last))
            .map(|(_, ([a, b], doors))| {
                let room = |door| if door { 0.14 } else { 0.2 };
                [a + room(doors[0]), b - room(doors[1])]
            })
            .filter(|[a, b]| b - a > 0.9)
            .collect()
    }

    /// The outline of its right half from the eaves to the middle of the roof, as `z` and height.
    pub fn roof_line(&self) -> Vec<[f32; 2]> {
        let w = self.side_m;
        if self.clerestory {
            return vec![
                [w, EAVE_M],
                [0.94 * w, 2.27],
                [0.8 * w, 2.36],
                [0.56 * w, 2.42],
                [0.54 * w, 2.62],
                [0.4 * w, 2.7],
                [0.0, 2.74],
            ];
        }
        const STEPS: usize = 7;
        (0..=STEPS)
            .map(|i| {
                let (s, c) = (i as f32 / STEPS as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
                [w * c.max(0.0).powf(0.62), EAVE_M + 0.5 * s.powf(0.9)]
            })
            .collect()
    }

    /// The same inside it.
    pub fn ceiling_line(&self) -> Vec<[f32; 2]> {
        let w = self.side_m - SKIN_M;
        if self.clerestory {
            let roof = self.roof_line();
            let mut line = vec![[w, 2.08]];
            line.extend(roof[1..].iter().map(|[z, y]| [z * 0.93, y - 0.07]));
            return line;
        }
        vec![[w, 2.08], [0.88 * w, 2.2], [0.6 * w, 2.26], [0.0, 2.28]]
    }

    /// The colour of its side at a height.
    pub fn side_at(&self, y: f32) -> Colour {
        if let Some((low, high, colour)) = self.band
            && (low..high).contains(&y)
        {
            return colour;
        }
        if let Finish::Ribbed(low, high) = self.finish
            && (low..high).contains(&y)
        {
            let rib = (((y - low) / RIB_M) as u32).is_multiple_of(2);
            return dim(self.side, if rib { 1.08 } else { 0.72 });
        }
        self.side
    }

    /// The heights at which its side changes colour, in order.
    pub fn changes(&self) -> Vec<f32> {
        let mut at: Vec<f32> = Vec::new();
        if let Some((low, high, _)) = self.band {
            at.extend([low, high]);
        }
        if let Finish::Ribbed(low, high) = self.finish {
            let count = ((high - low) / RIB_M).round() as usize;
            at.extend((0..=count).map(|i| low + i as f32 * RIB_M));
        }
        at.sort_by(f32::total_cmp);
        at
    }
}

const RIB_M: f32 = 0.05;
