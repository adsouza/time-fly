//! Shared grove helper lifted from `world/parks.rs`.

use super::*;

const LEAF: Colour = [50, 107, 68];
const LIME: Colour = [144, 173, 79];
const BARK: Colour = [105, 76, 48];

pub fn grove(s: &mut Site, n: usize, at: impl Fn(f32) -> [f32; 2], y: f32, h: f32) {
    for i in 0..n {
        let [x, z] = at(i as f32 / n as f32);
        let a = h * (0.8 + 0.1 * (i * 7 % 5) as f32);
        if s.near() {
            s.block(BARK, [x, z, 0.085 * a, 0.085 * a], y, y + a * 0.55);
        }
        let r = a * 0.36;
        s.roundel(
            [LEAF, LIME, [64, 126, 64]][i % 3],
            [x, z],
            &[
                (r * 0.5, y + a * 0.28),
                (r, y + a * 0.56),
                (r * 0.78, y + a * 0.84),
                (0., y + a),
            ],
        );
    }
}
