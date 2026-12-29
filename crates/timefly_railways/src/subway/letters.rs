//! Letters five squares wide and seven high, as a mosaic's setter or a stencil makes them, and
//! Beijing's Chinese ones in finer squares.

use bevy_math::{Vec2, Vec3};
use timefly_core::transport::subway::beijing::{self, LETTER};
use timefly_core::transport::subway::{Division, Station};

use super::paint::{Colour, Paint};

const WIDE: f32 = 5.0;
const HIGH: f32 = 7.0;
/// How many of those squares a Chinese letter is wide and high, with the room round it.
const HANZI: f32 = 9.0;

/// Each letter's seven rows from the top, five bits each, the leftmost highest.
#[rustfmt::skip]
const LETTERS: [(char, [u8; 7]); 43] = [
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
];

/// A letter's rows; an unknown one is blank.
fn rows(c: char) -> [u8; 7] {
    let c = c.to_ascii_uppercase();
    let known = LETTERS.iter().find(|(letter, _)| *letter == c);
    known.map_or([0; 7], |(_, rows)| *rows)
}

/// How many squares it is from one letter to the next.
fn advance(c: char) -> f32 {
    beijing::letter(c).map_or(WIDE + 1.0, |_| HANZI)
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
        let sign = beijing::line(name).map_or(name, |line| &line.sign);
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
            if let Some(rows) = beijing::letter(c) {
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
            for (row, bits) in rows(c).into_iter().enumerate() {
                let top = at.y + height / 2.0 - row as f32 * unit;
                let lit = |x: u8| x < 5 && bits & (16 >> x) != 0;
                let mut x = 0;
                while x < 5 {
                    let from = x;
                    while lit(x) {
                        x += 1;
                    }
                    if x > from {
                        let middle =
                            Vec2::new(left + f32::from(from + x) / 2.0 * unit, top - unit / 2.0);
                        let half = Vec2::new(f32::from(x - from), 1.0) * unit / 2.0;
                        self.panel(paint, middle, half, out, colour);
                    }
                    x += 1;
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
    // "42 St-Port Authority Bus Terminal": the street first, then what stands there.
    full.split(['-', '('])
        .next()
        .unwrap_or(&full)
        .trim()
        .chars()
        .take(most)
        .collect()
}

/// A station's name as its signs have it: Beijing's in both its languages where there is room.
pub(super) fn both(station: &Station, most: usize) -> String {
    let name = shown(station.sign(), most);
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
    if let Some(line) = beijing::line(name) {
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
            let signs = signs.map(|r| beijing::line(r).map_or(r, |l| &l.sign));
            for c in both(s, 24)
                .chars()
                .chain(shown(&s.name, 24).chars())
                .chain(signs.flat_map(|r| r.chars()))
            {
                let known = beijing::letter(c).is_some() || rows(c) != [0; 7];
                assert!(c == ' ' || known, "{c:?} in {}", s.name);
            }
            assert!(both(s, 24).chars().count() <= 24);
        }
    }

    #[test]
    fn a_chinese_letter_is_cut_into_few_blocks() {
        let rows = beijing::letter('门').expect("a gate");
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
