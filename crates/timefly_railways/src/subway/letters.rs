//! Letters five squares wide and seven high, as a mosaic's setter or a stencil makes them.

use bevy_math::{Vec2, Vec3};

use super::paint::{Colour, Paint};

const WIDE: f32 = 5.0;
const HIGH: f32 = 7.0;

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

/// How wide (m) `text` is in letters `height` high.
pub(super) fn width(text: &str, height: f32) -> f32 {
    let n = text.chars().count() as f32;
    (n * (WIDE + 1.0) - 1.0) * height / HIGH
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

    /// A disc on it with the route `name` in its middle.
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
        self.write(paint, name, at, radius * 1.15, 0.018, ink[1]);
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

/// A route's colours on the signs: its disc and its letter.
pub(super) fn route(name: &str) -> [u32; 2] {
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
            for c in shown(&s.name, 24)
                .chars()
                .chain(s.routes.iter().flat_map(|r| r.chars()))
            {
                assert!(c == ' ' || rows(c) != [0; 7], "{c:?} in {}", s.name);
            }
            assert!(shown(&s.name, 24).chars().count() <= 24);
        }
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
