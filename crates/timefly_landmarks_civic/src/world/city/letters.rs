//! Block letters in rods, for signs, girders and a ship's name.
use super::*;

/// A letter's strokes, as pairs of points on a grid of three by three read row by row.
fn strokes(letter: char) -> &'static str {
    match letter {
        'A' => "06022835",
        'B' => "022448866034",
        'C' => "200668",
        'D' => "0115577660",
        'E' => "20066834",
        'F' => "200634",
        'G' => "2006688554",
        'H' => "062835",
        'I' => "17",
        'K' => "063238",
        'L' => "0668",
        'M' => "60044228",
        'N' => "600882",
        'O' => "02288660",
        'P' => "60022553",
        'R' => "6002255348",
        'S' => "2003355886",
        'T' => "0217",
        'U' => "066882",
        'V' => "0772",
        'W' => "06644882",
        'Y' => "042447",
        'Z' => "022668",
        _ => "",
    }
}

/// How a word is lettered: its colour, a letter's width and height, the pitch from one letter to
/// the next, and the stroke's half thickness (m).
pub(super) struct Lettering {
    pub colour: Colour,
    pub size: [f32; 2],
    pub pitch: f32,
    pub stroke: f32,
}

impl Lettering {
    /// Each stroke's two ends as `word` lies in the plane `z`, centred on `x`, from `foot` up.
    fn lines(&self, word: &str, [x, foot, z]: [f32; 3]) -> Vec<[Vec3; 2]> {
        let [w, h] = self.size;
        let first = x - self.pitch * (word.len() as f32 - 1.) / 2.;
        let mut lines = Vec::new();
        for (i, letter) in word.chars().enumerate() {
            let at = |c: u8| {
                let n = f32::from(c - b'0');
                Vec3::new(
                    first + self.pitch * i as f32 + (n % 3. - 1.) * w / 2.,
                    foot + h * (1. - (n / 3.).floor() / 2.),
                    z,
                )
            };
            let pairs = strokes(letter).as_bytes().as_chunks::<2>().0;
            lines.extend(pairs.iter().map(|pair| pair.map(at)));
        }
        lines
    }

    /// Spell `word` in the plane `z`, centred on `x`, from `foot` up, to be read from `+z`.
    /// Letters large enough to fly between are solid; painted ones are not.
    pub(super) fn spell(&self, s: &mut Site, word: &str, at: [f32; 3], solid: bool) {
        for [a, b] in self.lines(word, at) {
            if solid {
                s.beam(self.colour, a, b, self.stroke);
            } else {
                s.rod(self.colour, a, b, self.stroke);
            }
        }
    }

    /// Paint `word` flat on a wall that faces `+z`, placed as [`Lettering::spell`] places it.
    pub(super) fn paint(&self, s: &mut Site, word: &str, at: [f32; 3]) {
        for [a, b] in self.lines(word, at) {
            let along = (b - a).normalize_or_zero() * self.stroke;
            let across = along.cross(Vec3::Z);
            let (a, b) = (a - along, b + along);
            let stroke = [a - across, b - across, b + across, a + across];
            face(s.m.part(self.colour), &stroke, Vec3::Z);
        }
    }
}
