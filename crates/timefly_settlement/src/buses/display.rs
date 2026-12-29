//! What a bus says: its number and where it is going, or its line's name.
use super::*;

/// The numbers and ends of some routes through central London. The buses only carry the names:
/// they don't follow the routes.
const TODAY: [(&str, &str); 8] = [
    ("11", "FULHAM"),
    ("15", "BLACKWALL"),
    ("24", "PIMLICO"),
    ("38", "VICTORIA"),
    ("73", "OXFORD ST"),
    ("88", "CAMDEN"),
    ("139", "WATERLOO"),
    ("14", "PUTNEY"),
];
/// The same for most of the last century.
const LAST_CENTURY: [(&str, &str); 8] = [
    ("11", "LIVERPOOL ST"),
    ("15", "EAST HAM"),
    ("24", "PIMLICO"),
    ("38", "VICTORIA"),
    ("73", "KINGS CROSS"),
    ("88", "ACTON"),
    ("9", "MORTLAKE"),
    ("14", "PUTNEY"),
];
/// Horse buses had no numbers: a line went by its name and its colour ([`horses::livery`]).
/// These are the names Henry Charles Moore still saw about in 1902 ("Omnibuses and Cabs").
const HORSE_LINES: [(&str, &str); 5] = [
    ("ROYAL BLUE", "VICTORIA"),
    ("FAVORITE", "HOLLOWAY"),
    ("ATLAS", "CAMBERWELL"),
    ("PARAGON", "BRIXTON"),
    ("TIMES", "PECKHAM"),
];
/// The W-11 between New Karachi and Keamari, by way of Saddar and the Merewether Tower.
const KARACHI: [(&str, &str); 4] = [
    ("W-11", "KEAMARI"),
    ("W-11", "NEW KARACHI"),
    ("W-11", "SADDAR"),
    ("W-11", "TOWER"),
];

/// What the buses of `kind` say: a number, or a line's name, and an end of the route.
pub fn routes(kind: Kind) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::LowFloor => &TODAY,
        Kind::Minibus => &KARACHI,
        Kind::NycEms => &[("NYC EMS", "AMBULANCE")],
        Kind::Fdny => &[("FDNY", "AMBULANCE")],
        Kind::Knifeboard | Kind::GardenSeat => &HORSE_LINES,
        // They say nothing.
        Kind::Car(_) | Kind::Trike(..) | Kind::Cart(_) => &[],
        _ => &LAST_CENTURY,
    }
}

const AMBER: [u8; 3] = [255, 176, 40];
const GOLD: [u8; 3] = [214, 170, 84];

/// The letters' rows from the top, three dots each, the left one first.
const LETTERS: [(char, [u8; 5]); 32] = [
    ('-', [0b000, 0b000, 0b111, 0b000, 0b000]),
    ('1', [0b010, 0b110, 0b010, 0b010, 0b111]),
    ('2', [0b111, 0b001, 0b111, 0b100, 0b111]),
    ('3', [0b111, 0b001, 0b111, 0b001, 0b111]),
    ('4', [0b101, 0b101, 0b111, 0b001, 0b001]),
    ('5', [0b111, 0b100, 0b111, 0b001, 0b111]),
    ('7', [0b111, 0b001, 0b010, 0b010, 0b010]),
    ('8', [0b111, 0b101, 0b111, 0b101, 0b111]),
    ('9', [0b111, 0b101, 0b111, 0b001, 0b111]),
    ('A', [0b010, 0b101, 0b111, 0b101, 0b101]),
    ('B', [0b110, 0b101, 0b110, 0b101, 0b110]),
    ('C', [0b111, 0b100, 0b100, 0b100, 0b111]),
    ('D', [0b110, 0b101, 0b101, 0b101, 0b110]),
    ('E', [0b111, 0b100, 0b110, 0b100, 0b111]),
    ('F', [0b111, 0b100, 0b110, 0b100, 0b100]),
    ('G', [0b111, 0b100, 0b101, 0b101, 0b111]),
    ('H', [0b101, 0b101, 0b111, 0b101, 0b101]),
    ('I', [0b111, 0b010, 0b010, 0b010, 0b111]),
    ('K', [0b101, 0b101, 0b110, 0b101, 0b101]),
    ('L', [0b100, 0b100, 0b100, 0b100, 0b111]),
    ('M', [0b101, 0b111, 0b111, 0b101, 0b101]),
    ('N', [0b110, 0b101, 0b101, 0b101, 0b101]),
    ('O', [0b111, 0b101, 0b101, 0b101, 0b111]),
    ('P', [0b111, 0b101, 0b111, 0b100, 0b100]),
    ('R', [0b110, 0b101, 0b110, 0b101, 0b101]),
    ('S', [0b111, 0b100, 0b111, 0b001, 0b111]),
    ('T', [0b111, 0b010, 0b010, 0b010, 0b010]),
    ('U', [0b101, 0b101, 0b101, 0b101, 0b111]),
    ('V', [0b101, 0b101, 0b101, 0b101, 0b010]),
    ('W', [0b101, 0b101, 0b111, 0b111, 0b101]),
    ('Y', [0b101, 0b101, 0b010, 0b010, 0b010]),
    ('X', [0b101, 0b101, 0b010, 0b101, 0b101]),
];

/// A letter's rows; a blank for one that has none.
fn dots(letter: char) -> [u8; 5] {
    LETTERS
        .iter()
        .find(|(c, _)| *c == letter)
        .map_or([0; 5], |(_, rows)| *rows)
}

/// A line of writing: the middle of its top edge, the way it faces and a dot's size (m).
#[derive(Copy, Clone)]
pub(super) struct Line {
    pub at: Vec3,
    pub out: Vec3,
    pub dot: f32,
}

fn width(text: &str, dot: f32) -> f32 {
    (text.chars().count() * 4 - 1) as f32 * dot
}

impl Line {
    /// Writes `text` in dots that fill this share of their squares.
    pub fn write(self, b: &mut Builder, text: &str, fill: f32) {
        let way = -self.out.cross(Vec3::Y);
        let start = self.at - way * width(text, self.dot) / 2.0;
        let (right, down) = (way * self.dot, -Vec3::Y * self.dot);
        for (k, letter) in text.chars().enumerate() {
            for (row, bits) in dots(letter).into_iter().enumerate() {
                for column in (0..3).filter(|c| bits & (0b100 >> c) != 0) {
                    let x = right * (k * 4 + column) as f32;
                    let p = start + x + down * row as f32;
                    let (r, d) = (right * fill, down * fill);
                    b.add(&[p + d, p + d + r, p + r, p], &[[0, 1, 2], [0, 2, 3]]);
                }
            }
        }
    }
}

/// What a board says of the bus's route.
#[derive(Copy, Clone)]
enum Text {
    /// Its number, or its line's name.
    Name,
    End,
}

/// A board with writing in its middle.
#[derive(Copy, Clone)]
struct Board {
    at: [f32; 3],
    out: Vec3,
    /// Its width and height (m).
    size: [f32; 2],
    text: Text,
    dot: f32,
}

/// How far (m) a board stands off its bus, and its letters off the board.
const THICK_M: f32 = 0.03;
const OFF_M: f32 = 0.006;

const FRONT: Vec3 = Vec3::X;
const BACK: Vec3 = Vec3::NEG_X;
const LEFT: Vec3 = Vec3::NEG_Z;
const RIGHT: Vec3 = Vec3::Z;
pub(super) const SIDES: [Vec3; 2] = [RIGHT, LEFT];

/// The boards of a make of bus, and the paints of the boards and of what they say.
struct Signs {
    boards: Vec<Board>,
    /// `None` where the letters are painted on the bus itself.
    board: Option<[u8; 3]>,
    ink: Paint,
}

fn signs_of(kind: Kind) -> Signs {
    let end = kind.build().length_m as f32 / 2.0;
    let side = half_width_m(kind);
    let board = |at, out, size, text, dot| Board {
        at,
        out,
        size,
        text,
        dot,
    };
    use Text::{End, Name};
    // A number over an end, as roller blinds had them, on the front and the back.
    let blinds = |x: f32, y: f32, z: f32, out| {
        [
            board([x, y + 0.13, z], out, [1.66, 0.46], Name, 0.076),
            board([x, y - 0.21, z], out, [1.66, 0.24], End, 0.033),
        ]
    };
    match kind {
        Kind::Car(_) | Kind::Trike(..) | Kind::Cart(_) => Signs {
            boards: Vec::new(),
            board: None,
            ink: Paint::Fixed(GOLD),
        },
        Kind::LowFloor => Signs {
            boards: vec![
                board([end - 0.09, 2.47, 0.4], FRONT, [1.3, 0.5], End, 0.033),
                board([end - 0.09, 2.47, -0.62], FRONT, [0.82, 0.5], Name, 0.07),
                board([-end, 2.47, 0.55], BACK, [0.8, 0.44], Name, 0.065),
                board([3.1, 2.47, -side], LEFT, [0.5, 0.36], Name, 0.04),
                board([2.3, 2.47, -side], LEFT, [1.1, 0.36], End, 0.028),
            ],
            board: Some(BLACK),
            ink: Paint::Lit(AMBER),
        },
        Kind::Metrobus => Signs {
            boards: vec![
                board([end - 0.02, 2.5, 0.34], FRONT, [1.52, 0.42], End, 0.03),
                board([end - 0.02, 2.5, -0.74], FRONT, [0.66, 0.42], Name, 0.066),
                board([-end, 2.5, 0.0], BACK, [0.7, 0.4], Name, 0.06),
                board([end - 1.9, 2.36, -side], LEFT, [0.7, 0.3], Name, 0.045),
            ],
            board: Some(BLACK),
            ink: Paint::Fixed(WHITE),
        },
        Kind::Rt | Kind::Routemaster => {
            let mut boards = blinds(end - 0.02, 2.62, 0.0, FRONT).to_vec();
            boards.extend(blinds(-end + 0.02, 2.62, 0.0, BACK));
            boards.push(board(
                [-end + 0.75, 2.56, -side],
                LEFT,
                [0.8, 0.34],
                Name,
                0.05,
            ));
            Signs {
                boards,
                board: Some(BLACK),
                ink: Paint::Fixed(WHITE),
            }
        }
        // Black on white boards.
        Kind::Ns => {
            let mut boards = blinds(end - 0.58, 2.62, 0.0, FRONT).to_vec();
            boards.extend([
                board([-end + 0.02, 2.78, 0.1], BACK, [0.8, 0.42], Name, 0.06),
                board([0.2, 2.62, -side], LEFT, [2.6, 0.3], End, 0.044),
                board([0.2, 2.62, side], RIGHT, [2.6, 0.3], End, 0.044),
            ]);
            Signs {
                boards,
                board: Some(WHITE),
                ink: Paint::Fixed(BLACK),
            }
        }
        // Who runs it on its sides and its back doors, and what it is over the cab.
        Kind::NycEms | Kind::Fdny => {
            let [front, back] = [0.71, -end + 0.115];
            let (big, middle) = if kind == Kind::Fdny {
                (0.085, 1.72)
            } else {
                (0.05, 1.72)
            };
            Signs {
                boards: vec![
                    board([-middle, 2.12, -side - 0.01], LEFT, [0.0; 2], Name, big),
                    board([-middle, 2.12, side + 0.01], RIGHT, [0.0; 2], Name, big),
                    board([-middle, 1.72, -side - 0.01], LEFT, [0.0; 2], End, 0.032),
                    board([-middle, 1.72, side + 0.01], RIGHT, [0.0; 2], End, 0.032),
                    board([front, 2.36, 0.0], FRONT, [0.0; 2], End, 0.036),
                    board([end + 0.03, 0.61, 0.0], FRONT, [0.0; 2], Name, 0.022),
                    board([back, 2.36, 0.0], BACK, [0.0; 2], Name, 0.036),
                ],
                board: None,
                ink: Paint::Fixed(if kind == Kind::Fdny {
                    RED
                } else {
                    ambulance::BLUE
                }),
            }
        }
        // Across the crest, over the front door and over the back window.
        Kind::Minibus => Signs {
            boards: vec![
                board([end + 0.02, 2.37, 0.0], FRONT, [0.86, 0.3], Name, 0.05),
                board([-end - 0.01, 2.37, 0.0], BACK, [0.8, 0.3], Name, 0.046),
                board([0.9, 2.42, -side - 0.01], LEFT, [1.5, 0.24], End, 0.032),
            ],
            board: Some(WHITE),
            ink: Paint::Fixed(RED),
        },
        Kind::Knifeboard | Kind::GardenSeat => {
            let body = wheels::body(kind).expect("a horse bus");
            let [name, end] = horses::boards(kind);
            let x = (body.front + body.back) / 2.0;
            let boards = [(LEFT, -1.0), (RIGHT, 1.0)]
                .into_iter()
                .flat_map(|(out, z)| {
                    [
                        board([x, name.0, z * name.1], out, [0.0; 2], Name, 0.038),
                        board([x, end.0, z * end.1], out, [0.0; 2], End, 0.03),
                    ]
                });
            Signs {
                boards: boards.collect(),
                board: None,
                ink: Paint::Fixed(GOLD),
            }
        }
    }
}

/// The boards that a bus's letters stand on.
pub(super) fn boards(shapes: &mut Shapes, kind: Kind) {
    let signs = signs_of(kind);
    let Some(colour) = signs.board else {
        return;
    };
    for board in signs.boards {
        let across = board.out.cross(Vec3::Y).abs() * board.size[0];
        let size = across + Vec3::Y * board.size[1] + board.out.abs() * THICK_M * 2.0;
        let b = shapes.fixed(colour);
        b.cuboid(board.at.into(), size, Quat::IDENTITY);
    }
}

pub(super) fn signs(kind: Kind, route: usize) -> (Paint, Mesh) {
    let routes = routes(kind);
    let (name, end) = routes[route % routes.len()];
    let signs = signs_of(kind);
    let mut b = Builder::default();
    for board in signs.boards {
        let thick = if signs.board.is_some() { THICK_M } else { 0.0 };
        let line = Line {
            at: Vec3::from(board.at) + board.out * (thick + OFF_M) + Vec3::Y * board.dot * 2.5,
            out: board.out,
            dot: board.dot,
        };
        let text = match board.text {
            Text::Name => name,
            Text::End => end,
        };
        // Lamps stand a little apart; a sign writer's strokes run together.
        let fill = if matches!(signs.ink, Paint::Lit(_)) {
            0.86
        } else {
            1.0
        };
        line.write(&mut b, text, fill);
    }
    (signs.ink, b.mesh())
}

/// Writes the owner's name in gold on both sides of a bus, its middle `x` along it and `y` up.
pub(super) fn owner(shapes: &mut Shapes, name: &str, [x, y, side]: [f32; 3], dot: f32) {
    for out in [LEFT, RIGHT] {
        let line = Line {
            at: Vec3::new(x, y + dot * 2.5, 0.0) + out * (side + OFF_M),
            out,
            dot,
        };
        line.write(shapes.fixed(GOLD), name, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_can_be_written_and_fits_its_board() {
        for kind in Kind::ALL {
            for (name, end) in routes(kind) {
                for letter in name.chars().chain(end.chars()).filter(|c| *c != ' ') {
                    assert_ne!(dots(letter), [0; 5], "{letter}");
                }
                for board in signs_of(kind).boards {
                    let text = match board.text {
                        Text::Name => name,
                        Text::End => end,
                    };
                    let room = if board.size[0] > 0.0 {
                        board.size[0] - 0.02
                    } else {
                        2.4
                    };
                    assert!(width(text, board.dot) < room, "{kind:?} {text}");
                }
            }
        }
        assert!(
            "GENERAL LONDON TRANSPORT"
                .chars()
                .all(|c| c == ' ' || dots(c) != [0; 5])
        );
    }

    #[test]
    fn letters_read_from_left_to_right_and_face_out() {
        for out in [FRONT, BACK, LEFT, RIGHT] {
            let mut b = Builder::default();
            let line = Line {
                at: Vec3::ZERO,
                out,
                dot: 1.0,
            };
            line.write(&mut b, "L", 1.0);
            for [p, q, r] in b.faces() {
                assert!((q - p).cross(r - p).dot(out) > 0.0);
            }
            // Seen from outside, an L's foot is to the right of its stem.
            let viewer_right = Vec3::Y.cross(out);
            let foot = b.positions().iter().filter(|p| p.y < -4.0);
            assert!(foot.map(|p| p.dot(viewer_right)).fold(0.0, f32::max) > 1.0);
        }
    }
}
