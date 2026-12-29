//! What the games of about 1991 are drawn on: a picture of coloured dots, a dot to a texel.

use super::{DIGITS, HIGH, WIDE};

/// How many pictures a second the games have.
pub const GAME_HZ: f32 = 30.0;

/// A colour as sRGB, 0 to 1.
pub type Rgb = [f32; 3];

pub fn rgb(hex: u32) -> Rgb {
    [16, 8, 0].map(|s| ((hex >> s) & 0xFF) as f32 / 255.0)
}

/// A picture that is being drawn.
#[derive(Clone)]
pub struct Canvas(Vec<Rgb>);

impl Canvas {
    pub fn new(ground: u32) -> Self {
        Self(vec![rgb(ground); (WIDE * HIGH) as usize])
    }

    pub fn dot(&mut self, x: i32, y: i32, c: u32) {
        if (0..WIDE as i32).contains(&x) && (0..HIGH as i32).contains(&y) {
            self.0[(y * WIDE as i32 + x) as usize] = rgb(c);
        }
    }

    pub fn at(&self, x: u32, y: u32) -> Rgb {
        self.0[(y * WIDE + x) as usize]
    }

    /// A box from its left and top corner, `w` wide and `h` high.
    pub fn block(&mut self, [x, y]: [i32; 2], [w, h]: [i32; 2], c: u32) {
        for v in y..y + h {
            for u in x..x + w {
                self.dot(u, v, c);
            }
        }
    }

    /// A round spot of `size` dots across, without the dots that `gone` says are not there (from
    /// its middle, right and down).
    pub fn spot(&mut self, [x, y]: [i32; 2], size: i32, c: u32, gone: impl Fn(f32, f32) -> bool) {
        let half = size as f32 / 2.0;
        for v in 0..size {
            for u in 0..size {
                let (p, q) = (u as f32 + 0.5 - half, v as f32 + 0.5 - half);
                if p.hypot(q) <= half + 0.05 && !gone(p, q) {
                    self.dot(x + u, y + v, c);
                }
            }
        }
    }

    /// A figure drawn as rows of letters, each in the colour `of` it, if it has one.
    pub fn figure(&mut self, rows: &[&str], [x, y]: [i32; 2], of: impl Fn(u8) -> Option<u32>) {
        for (v, row) in (y..).zip(rows) {
            for (u, letter) in (x..).zip(row.bytes()) {
                if let Some(c) = of(letter) {
                    self.dot(u, v, c);
                }
            }
        }
    }

    /// The number `n`, its last digit ending before `right`.
    pub fn number(&mut self, mut n: u32, [right, y]: [i32; 2], c: u32) {
        let mut x = right - 3;
        loop {
            let digit = DIGITS[(n % 10) as usize];
            for k in (0..15).filter(|k| digit >> (14 - k) & 1 == 1) {
                self.dot(x + k % 3, y + k / 3, c);
            }
            n /= 10;
            x -= 4;
            if n == 0 {
                return;
            }
        }
    }
}

/// The picture of a game played once from start to end and then shown over and over.
pub fn frame<F>(played: &[F], t: f32) -> &F {
    &played[(t.max(0.0) * GAME_HZ) as usize % played.len()]
}
