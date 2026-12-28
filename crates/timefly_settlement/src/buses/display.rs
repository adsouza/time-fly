//! A bus's number and where it is going, in amber dots.
use super::*;

/// The numbers and ends of some routes through central London. The buses only carry the names:
/// they don't follow the routes.
pub const ROUTES: [(&str, &str); 8] = [
    ("11", "FULHAM"),
    ("15", "BLACKWALL"),
    ("24", "PIMLICO"),
    ("38", "VICTORIA"),
    ("73", "OXFORD ST"),
    ("88", "CAMDEN"),
    ("139", "WATERLOO"),
    ("14", "PUTNEY"),
];
const AMBER: [u8; 3] = [255, 176, 40];

/// The letters' rows from the top, three dots each, the left one first.
const LETTERS: [(char, [u8; 5]); 30] = [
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

/// A place for writing: the top left corner of its first letter and the way its face looks.
#[derive(Copy, Clone)]
struct Line {
    at: Vec3,
    out: Vec3,
    /// A dot's size (m).
    dot: f32,
}

fn width(text: &str, dot: f32) -> f32 {
    (text.chars().count() * 4 - 1) as f32 * dot
}

impl Line {
    fn write(self, b: &mut Builder, text: &str) {
        let right = -self.out.cross(Vec3::Y) * self.dot;
        let down = -Vec3::Y * self.dot;
        for (k, letter) in text.chars().enumerate() {
            for (row, bits) in dots(letter).into_iter().enumerate() {
                for column in (0..3).filter(|c| bits & (0b100 >> c) != 0) {
                    let x = right * (k * 4 + column) as f32;
                    let p = self.at + x + down * row as f32;
                    // Dots stand a little apart.
                    let (r, d) = (right * 0.86, down * 0.86);
                    b.add(&[p + d, p + d + r, p + r, p], &[[0, 1, 2], [0, 2, 3]]);
                }
            }
        }
    }
}

const FRONT: f32 = END - 0.06;
/// How far (m) the letters stand off their box.
const OFF: f32 = 0.006;

/// The dark boxes behind the letters.
pub(super) fn housings(black: &mut Builder) {
    block(black, [FRONT - 0.05, 2.47, 0.0], [0.1, 0.52, 2.06]);
    block(black, [-END - 0.005, 2.47, 0.55], [0.03, 0.44, 0.8]);
    block(black, [2.7, 2.47, -SIDE - 0.01], [1.5, 0.36, 0.04]);
}

pub(super) fn lit(route: usize) -> ([u8; 3], Mesh) {
    let (number, end) = ROUTES[route % ROUTES.len()];
    let mut b = Builder::default();
    // On the front the end is on the left as it is read, the number on the right.
    let front = |z: f32, y: f32, dot| Line {
        at: Vec3::new(FRONT + OFF, y, z),
        out: Vec3::X,
        dot,
    };
    front(0.96, 2.53, 0.033).write(&mut b, end);
    front(-0.96 + width(number, 0.07), 2.645, 0.07).write(&mut b, number);
    let half = width(number, 0.065) / 2.0;
    Line {
        at: Vec3::new(-END - 0.02 - OFF, 2.63, 0.55 - half),
        out: -Vec3::X,
        dot: 0.065,
    }
    .write(&mut b, number);
    Line {
        at: Vec3::new(3.38, 2.55, -SIDE - 0.03 - OFF),
        out: -Vec3::Z,
        dot: 0.033,
    }
    .write(&mut b, &format!("{number} {end}"));
    (AMBER, b.mesh())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_can_be_written_and_fits_its_box() {
        for (number, end) in ROUTES {
            for letter in number.chars().chain(end.chars()).filter(|c| *c != ' ') {
                assert_ne!(dots(letter), [0; 5], "{letter}");
            }
            assert!(width(end, 0.033) + width(number, 0.07) < 1.85, "{end}");
            assert!(width(number, 0.033) + width(end, 0.033) < 1.4, "{end}");
        }
    }

    #[test]
    fn letters_read_from_left_to_right_and_face_out() {
        for out in [Vec3::X, -Vec3::X, -Vec3::Z] {
            let mut b = Builder::default();
            let line = Line {
                at: Vec3::ZERO,
                out,
                dot: 1.0,
            };
            line.write(&mut b, "L");
            for [p, q, r] in b.faces() {
                assert!((q - p).cross(r - p).dot(out) > 0.0);
            }
            // Seen from outside, an L's foot is to the right of its stem.
            let viewer_right = Vec3::Y.cross(out);
            let foot = b.positions().iter().filter(|p| p.y < -4.0);
            assert!(foot.map(|p| p.dot(viewer_right)).fold(0.0, f32::max) > 2.0);
        }
    }
}
