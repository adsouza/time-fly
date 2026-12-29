//! What the pictures of flat screens and computers are drawn on: boxes, shapes and letters in
//! colour, on a picture of any size.

use bevy_math::{Vec2, vec2};

use super::canvas::{Rgb, rgb};
use super::{cover, slab};

/// The letters from `' '` to `'~'`, after how wide each is: a byte a texel, each in a cell of the
/// same size, one after another.
const LETTERS: &[u8] = include_bytes!("letters.a8");
const FIRST: u8 = b' ';
const MANY: usize = 95;
const CELL: [usize; 2] = [14, 13];

pub fn mixed(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

/// A picture that is being drawn.
#[derive(Clone)]
pub struct Screen {
    pub texels: Vec<Rgb>,
    pub size: [u32; 2],
}

impl Screen {
    pub fn new(size: [u32; 2], ground: u32) -> Self {
        Self {
            texels: vec![rgb(ground); (size[0] * size[1]) as usize],
            size,
        }
    }

    /// Paints `c` over the box from `lo` to `hi`, as much of it as `share` says for each texel's
    /// middle.
    pub fn paint(&mut self, lo: Vec2, hi: Vec2, c: Rgb, share: impl Fn(Vec2) -> f32) {
        let [wide, high] = self.size;
        for y in lo.y.max(0.0) as u32..(hi.y.ceil().max(0.0) as u32).min(high) {
            for x in lo.x.max(0.0) as u32..(hi.x.ceil().max(0.0) as u32).min(wide) {
                let on = &mut self.texels[(y * wide + x) as usize];
                *on = mixed(*on, c, share(vec2(x as f32 + 0.5, y as f32 + 0.5)));
            }
        }
    }

    /// A box from its left and top corner.
    pub fn block(&mut self, [x, y]: [f32; 2], [w, h]: [f32; 2], c: u32) {
        let (lo, size) = (vec2(x, y), vec2(w, h));
        let edge = |p| cover(slab(p, lo + size / 2.0, size / 2.0));
        self.paint(lo, lo + size, rgb(c), edge);
    }

    /// The outline, a texel wide, of the box from its left and top corner.
    pub fn frame(&mut self, [x, y]: [f32; 2], [w, h]: [f32; 2], c: u32) {
        self.block([x, y], [w, 1.0], c);
        self.block([x, y + h - 1.0], [w, 1.0], c);
        self.block([x, y], [1.0, h], c);
        self.block([x + w - 1.0, y], [1.0, h], c);
    }

    /// Writes `words` from `x` on, the top of the letters' cells at `y`; the end's `x`.
    pub fn write(&mut self, words: &str, [x, y]: [f32; 2], c: u32) -> f32 {
        let mut at = x;
        for k in places(words) {
            let cell = &LETTERS[MANY + k * CELL[0] * CELL[1]..][..CELL[0] * CELL[1]];
            let lo = vec2(at, y);
            let hi = lo + vec2(CELL[0] as f32, CELL[1] as f32);
            self.paint(lo, hi, rgb(c), |p| {
                let q = p - lo;
                f32::from(cell[q.y as usize * CELL[0] + q.x as usize]) / 255.0
            });
            at += f32::from(LETTERS[k]);
        }
        at
    }

    /// Writes `words` so that they end at `x`.
    pub fn write_to(&mut self, words: &str, [x, y]: [f32; 2], c: u32) {
        self.write(words, [x - wide(words), y], c);
    }
}

fn places(words: &str) -> impl Iterator<Item = usize> {
    words
        .bytes()
        .map(|b| usize::from(b.saturating_sub(FIRST)).min(MANY - 1))
}

/// How many texels wide `words` are.
pub fn wide(words: &str) -> f32 {
    places(words).map(|k| f32::from(LETTERS[k])).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_has_its_cell() {
        assert_eq!(LETTERS.len(), MANY * (1 + CELL[0] * CELL[1]));
        assert!(
            LETTERS[..MANY]
                .iter()
                .all(|w| (2..=CELL[0] as u8).contains(w))
        );
        assert!(wide("WWW") > wide("iii"));
    }
}
