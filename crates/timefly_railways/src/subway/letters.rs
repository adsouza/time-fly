//! Letters five squares wide and seven high, as a mosaic's setter or a stencil makes them, with
//! the marks over and under French ones, and Beijing's Chinese ones in finer squares.

use bevy_math::{Vec2, Vec3};
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::subway::cities::{self, LETTER};
use timefly_core::transport::subway::{Division, Station};

use super::paint::{Colour, Paint};

const WIDE: f32 = 5.0;
const HIGH: f32 = 7.0;
/// How many of those squares a Chinese letter is wide and high, with the room round it.
const HANZI: f32 = 9.0;

/// Each letter's seven rows from the top, five bits each, the leftmost highest.
#[rustfmt::skip]
const LETTERS: [(char, [u8; 7]); 45] = [
    ('A', [14, 17, 17, 31, 17, 17, 17]),
    ('B', [30, 17, 17, 30, 17, 17, 30]),
    ('C', [14, 17, 16, 16, 16, 17, 14]),
    ('D', [30, 17, 17, 17, 17, 17, 30]),
    ('E', [31, 16, 16, 30, 16, 16, 31]),
    ('F', [31, 16, 16, 30, 16, 16, 16]),
    ('G', [14, 17, 16, 23, 17, 17, 15]),
    ('H', [17, 17, 17, 31, 17, 17, 17]),
    ('I', [14, 4, 4, 4, 4, 4, 14]),
    ('J', [7, 2, 2, 2, 2, 18, 12]),
    ('K', [17, 18, 20, 24, 20, 18, 17]),
    ('L', [16, 16, 16, 16, 16, 16, 31]),
    ('M', [17, 27, 21, 21, 17, 17, 17]),
    ('N', [17, 25, 21, 19, 17, 17, 17]),
    ('O', [14, 17, 17, 17, 17, 17, 14]),
    ('P', [30, 17, 17, 30, 16, 16, 16]),
    ('Q', [14, 17, 17, 17, 21, 18, 13]),
    ('R', [30, 17, 17, 30, 20, 18, 17]),
    ('S', [15, 16, 16, 14, 1, 1, 30]),
    ('T', [31, 4, 4, 4, 4, 4, 4]),
    ('U', [17, 17, 17, 17, 17, 17, 14]),
    ('V', [17, 17, 17, 17, 17, 10, 4]),
    ('W', [17, 17, 17, 21, 21, 27, 17]),
    ('X', [17, 17, 10, 4, 10, 17, 17]),
    ('Y', [17, 17, 10, 4, 4, 4, 4]),
    ('Z', [31, 1, 2, 4, 8, 16, 31]),
    ('0', [14, 17, 19, 21, 25, 17, 14]),
    ('1', [4, 12, 4, 4, 4, 4, 14]),
    ('2', [14, 17, 1, 6, 8, 16, 31]),
    ('3', [30, 1, 1, 14, 1, 1, 30]),
    ('4', [2, 6, 10, 18, 31, 2, 2]),
    ('5', [31, 16, 30, 1, 1, 17, 14]),
    ('6', [14, 16, 16, 30, 17, 17, 14]),
    ('7', [31, 1, 2, 4, 8, 8, 8]),
    ('8', [14, 17, 17, 14, 17, 17, 14]),
    ('9', [14, 17, 17, 15, 1, 1, 14]),
    ('-', [0, 0, 0, 14, 0, 0, 0]),
    ('/', [1, 1, 2, 4, 8, 16, 16]),
    ('.', [0, 0, 0, 0, 0, 12, 12]),
    ('\'', [4, 4, 8, 0, 0, 0, 0]),
    ('(', [2, 4, 8, 8, 8, 4, 2]),
    (')', [8, 4, 2, 2, 2, 4, 8]),
    ('&', [8, 20, 20, 8, 21, 18, 13]),
    ('!', [4, 4, 4, 4, 4, 0, 4]),
    ('·', [0, 0, 0, 4, 0, 0, 0]),
];

/// The letters with a mark: the bare letter, the mark's rows as [`LETTERS`]'s, and how many
/// squares under the letter's top the first of them is.
#[rustfmt::skip]
const MARKED: [(char, char, [u8; 2], f32); 14] = [
    ('É', 'E', [2, 4], -2.4),
    ('È', 'E', [8, 4], -2.4),
    ('Ê', 'E', [4, 10], -2.4),
    ('Ë', 'E', [10, 0], -1.6),
    ('À', 'A', [8, 4], -2.4),
    ('Â', 'A', [4, 10], -2.4),
    ('Î', 'I', [4, 10], -2.4),
    ('Ï', 'I', [10, 0], -1.6),
    ('Ô', 'O', [4, 10], -2.4),
    ('Ù', 'U', [8, 4], -2.4),
    ('Û', 'U', [4, 10], -2.4),
    ('Ü', 'U', [10, 0], -1.6),
    ('Ÿ', 'Y', [10, 0], -1.6),
    ('Ç', 'C', [4, 12], 7.0),
];

/// A letter's rows; an unknown one is blank.
fn rows(c: char) -> [u8; 7] {
    let c = marked(c).map_or(c.to_ascii_uppercase(), |m| m.1);
    let known = LETTERS.iter().find(|(letter, _)| *letter == c);
    known.map_or([0; 7], |(_, rows)| *rows)
}

fn marked(c: char) -> Option<&'static (char, char, [u8; 2], f32)> {
    MARKED.iter().find(|m| m.0 == c)
}

/// How many squares it is from one letter to the next.
fn advance(c: char) -> f32 {
    cities::letter(c).map_or(WIDE + 1.0, |_| HANZI)
}

/// How wide (m) `text` is in letters `height` high.
pub(super) fn width(text: &str, height: f32) -> f32 {
    (text.chars().map(advance).sum::<f32>() - 1.0) * height / HIGH
}

/// The rectangles that a Chinese letter's squares make: from and to, across and down.
fn blocks(rows: &[u32; LETTER]) -> Vec<[usize; 4]> {
    let mut left = *rows;
    let mut found = Vec::new();
    for y in 0..LETTER {
        while left[y] != 0 {
            let from = left[y].leading_zeros() as usize + LETTER - 32;
            let run = (left[y] << (32 - LETTER + from)).leading_ones() as usize;
            let bits = ((1u32 << run) - 1) << (LETTER - from - run);
            let deep = left[y..].iter().take_while(|r| *r & bits == bits).count();
            for row in &mut left[y..y + deep] {
                *row &= !bits;
            }
            found.push([from, from + run, y, y + deep]);
        }
    }
    found
}

/// The runs of squares in a row of a letter, each from and to.
fn strokes(bits: u8) -> impl Iterator<Item = [u8; 2]> {
    let lit = move |x: u8| x < 5 && bits & (16 >> x) != 0;
    let starts = (0..5).filter(move |&x| lit(x) && (x == 0 || !lit(x - 1)));
    starts.map(move |from| [from, (from..=5).find(|&x| !lit(x)).unwrap_or(5)])
}

/// How high `text` can be, up to `most`, to be no wider than `wide`.
pub(super) fn fit(text: &str, most: f32, wide: f32) -> f32 {
    most.min(wide / width(text, 1.0))
}

/// A sign's face: the middle of it, the way its lines run and the way it faces, which are at a
/// right angle.
#[derive(Clone, Copy)]
pub(super) struct Board {
    pub centre: Vec3,
    pub along: Vec3,
    pub out: Vec3,
}

impl Board {
    pub fn at(&self, p: Vec2, out: f32) -> Vec3 {
        self.centre + self.along * p.x + self.out.cross(self.along) * p.y + self.out * out
    }

    /// The board that faces the other way, `thick` metres behind this one.
    pub fn back(&self, thick: f32) -> Self {
        Self {
            centre: self.centre - self.out * thick,
            along: -self.along,
            out: -self.out,
        }
    }

    /// A rectangle on it, `out` metres in front.
    pub fn panel(&self, paint: &mut Paint, at: Vec2, half: Vec2, out: f32, colour: Colour) {
        let c = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| self.at(at + half * Vec2::new(x, y), out));
        paint.quad(c, colour, self.out);
    }

    /// A disc on it with the sign of the route `name` in its middle.
    pub fn disc(&self, paint: &mut Paint, at: Vec2, radius: f32, name: &str, ink: [Colour; 2]) {
        const SIDES: usize = 20;
        let rim: Vec<_> = (0..SIDES)
            .map(|i| {
                let (s, c) = (i as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
                (
                    self.at(at + Vec2::new(c, s) * radius, 0.01),
                    ink[0],
                    Vec2::ZERO,
                )
            })
            .collect();
        paint.face(&rim, self.out);
        let sign = cities::line(name).map_or(name, |line| &line.sign);
        let height = if sign.len() > 1 { 0.85 } else { 1.15 };
        self.write(paint, sign, at, radius * height, 0.018, ink[1]);
    }

    /// `text` in letters `height` high, its middle at `at`. Squares side by side are one face.
    pub fn write(
        &self,
        paint: &mut Paint,
        text: &str,
        at: Vec2,
        height: f32,
        out: f32,
        colour: Colour,
    ) {
        let unit = height / HIGH;
        let mut left = at.x - width(text, height) / 2.0;
        for c in text.chars() {
            if let Some(rows) = cities::letter(c) {
                let fine = HANZI * unit / LETTER as f32;
                let top = at.y + HANZI * unit / 2.0;
                for [x0, x1, y0, y1] in blocks(rows) {
                    let middle = Vec2::new((x0 + x1) as f32, -((y0 + y1) as f32)) * fine / 2.0;
                    let half = Vec2::new((x1 - x0) as f32, (y1 - y0) as f32) * fine / 2.0;
                    self.panel(paint, Vec2::new(left, top) + middle, half, out, colour);
                }
                left += HANZI * unit;
                continue;
            }
            let mark = marked(c).map(|m| (m.2.into_iter(), m.3));
            let marks = mark.into_iter().flat_map(|(rows, from)| {
                rows.enumerate()
                    .map(move |(i, bits)| (from + i as f32, bits))
            });
            let own = rows(c).into_iter().enumerate();
            for (row, bits) in own.map(|(i, bits)| (i as f32, bits)).chain(marks) {
                let top = at.y + height / 2.0 - row * unit;
                for [from, to] in strokes(bits) {
                    let middle =
                        Vec2::new(left + f32::from(from + to) / 2.0 * unit, top - unit / 2.0);
                    let half = Vec2::new(f32::from(to - from), 1.0) * unit / 2.0;
                    self.panel(paint, middle, half, out, colour);
                }
            }
            left += (WIDE + 1.0) * unit;
        }
    }
}

/// `name` as the signs and the walls have it, in capitals and no longer than they have room for.
pub(super) fn shown(name: &str, most: usize) -> String {
    let full = name.to_uppercase();
    if full.chars().count() <= most {
        return full;
    }
    // "42 St-Port Authority Bus Terminal": the street first, then what stands there. In "Gare
    // Saint-Denis - Université" only the dash between the names parts them.
    let first = full.split(" - ").next().unwrap_or(&full);
    let first = if first.chars().count() > most {
        first.split(['-', '(']).next().unwrap_or(first)
    } else {
        first
    };
    first.trim().chars().take(most).collect()
}

/// The lines of `routes`, each once: a line's branches are one on the signs.
pub(super) fn lines(routes: &[String]) -> Vec<&String> {
    let sign = |r: &String| cities::line(r).map(|l| (&l.route[..2], &l.sign));
    let new = |(i, r): &(usize, &String)| {
        let own = sign(r);
        own.is_none() || routes[..*i].iter().all(|other| sign(other) != own)
    };
    let all = routes.iter().enumerate();
    all.filter(new).map(|(_, r)| r).collect()
}

/// A station's name as its signs have it: Beijing's in both its languages where there is room.
pub(super) fn both(station: &Station, most: usize, year: CalendarYear) -> String {
    let name = shown(station.sign(year), most);
    if station.division != Division::Beijing {
        return name;
    }
    let both = format!("{name} {}", station.name.to_uppercase());
    if both.chars().count() <= most {
        both
    } else {
        name
    }
}

/// A route's colours on the signs: its disc and its letter.
pub(super) fn route(name: &str) -> [u32; 2] {
    if let Some(line) = cities::line(name) {
        let [r, g, b] = [16, 8, 0].map(|shift| line.colour >> shift & 0xff);
        let pale = 3 * r + 6 * g + b > 1_650;
        return [line.colour, if pale { 0x10_10_10 } else { 0xff_ff_ff }];
    }
    match name {
        "1" | "2" | "3" => [0xd8_23_33, 0xff_ff_ff],
        "4" | "5" | "6" => [0x00_99_52, 0xff_ff_ff],
        "7" => [0x9a_38_a1, 0xff_ff_ff],
        "A" | "C" | "E" => [0x00_62_cf, 0xff_ff_ff],
        "B" | "D" | "F" | "M" => [0xeb_68_00, 0xff_ff_ff],
        "G" => [0x79_95_34, 0xff_ff_ff],
        "J" | "Z" => [0x8e_5c_33, 0xff_ff_ff],
        "L" => [0x7c_85_8c, 0xff_ff_ff],
        "N" | "Q" | "R" | "W" => [0xf6_bc_26, 0x10_10_10],
        _ => [0x7c_85_8c, 0xff_ff_ff],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_of_every_name_has_a_shape() {
        for s in timefly_core::transport::subway::stations() {
            let signs = s.routes.iter();
            let signs = signs.map(|r| cities::line(r).map_or(r, |l| &l.sign));
            let named = |year| shown(s.name_in(CalendarYear(year)), 40);
            for c in both(s, 24, CalendarYear::PRESENT)
                .chars()
                .chain(named(1900).chars())
                .chain(named(2026).chars())
                .chain(signs.flat_map(|r| r.chars()))
            {
                let known = cities::letter(c).is_some() || rows(c) != [0; 7];
                assert!(c == ' ' || known, "{c:?} in {}", s.name);
            }
            assert!(both(s, 24, CalendarYear::PRESENT).chars().count() <= 24);
        }
    }

    #[test]
    fn a_chinese_letter_is_cut_into_few_blocks() {
        let rows = cities::letter('门').expect("a gate");
        let blocks = blocks(rows);
        assert!(blocks.len() < 40, "{}", blocks.len());
        let mut again = [0u32; LETTER];
        for [x0, x1, y0, y1] in blocks {
            for (y, x) in (y0..y1).flat_map(|y| (x0..x1).map(move |x| (y, x))) {
                let square = 1 << (LETTER - 1 - x);
                assert_eq!(again[y] & square, 0);
                again[y] |= square;
            }
        }
        assert_eq!(&again, rows);
    }

    #[test]
    fn marks_stand_on_their_letters() {
        assert_eq!(strokes(0b10110).collect::<Vec<_>>(), [[0, 1], [2, 4]]);
        assert_eq!(strokes(0b11111).collect::<Vec<_>>(), [[0, 5]]);
        assert_eq!(rows('É'), rows('E'));
        assert_eq!(width("É", 0.7), width("E", 0.7));
        assert_eq!(shown("Église d'Auteuil", 20), "ÉGLISE D'AUTEUIL");
        assert_eq!(shown("Saint-Denis - Université", 13), "SAINT-DENIS");
    }

    #[test]
    fn a_lines_branches_are_one_on_the_signs() {
        let routes = ["PA7", "PA7I", "PA7B"].map(str::to_owned);
        assert_eq!(lines(&routes), ["PA7", "PA7B"]);
        let routes = ["A", "C"].map(str::to_owned);
        assert_eq!(lines(&routes), ["A", "C"]);
    }

    #[test]
    fn a_word_is_centred() {
        let board = Board {
            centre: Vec3::ZERO,
            along: Vec3::X,
            out: Vec3::Z,
        };
        let mut paint = Paint::default();
        board.write(&mut paint, "HI", Vec2::ZERO, 0.7, 0.0, [1.0; 3]);
        assert!((width("HI", 0.7) - 1.1).abs() < 1e-6);
        assert!(paint.mesh().count_vertices() > 0);
    }
}
