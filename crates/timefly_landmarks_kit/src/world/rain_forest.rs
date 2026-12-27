//! Shared forest terrain palette, wave noise, and canopy tree helpers for South and Southeast Asia.

use super::greek::order::spread;
use super::*;

/// The forest floor, and moss and grass where the sun gets in.
pub const FLOOR: Colour = [96, 98, 58];
pub const GRASS: Colour = [104, 124, 66];
pub const BARK: Colour = [122, 104, 84];
pub const LEAF: Colour = [64, 100, 48];
pub const ROCK: Colour = [122, 116, 102];
pub const WET: Colour = [82, 80, 74];
pub const WATER: Colour = [70, 122, 118];
pub const DARK: Colour = [46, 40, 36];
/// The top of the ground each model lays, clear of the pad it stands on.
pub const LOW: f32 = 0.66;

/// Slow waves with no straight lines in them, between -1 and 1.
pub fn waves(p: Vec2) -> f32 {
    0.5 * (0.9 * p.x + 1.3 * (0.6 * p.y).sin()).sin()
        + 0.3 * (1.7 * p.y - 0.8 * p.x + 0.7).sin()
        + 0.2 * (2.9 * p.x + 2.3 * p.y).sin()
}

/// 0 at `a`, 1 at `b`, with no corner at either.
pub fn eased(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Forest trees `[low, high]` tall over `half`, where `lo` gives them ground. The highest
/// stands at every distance.
pub fn rain_forest(
    s: &mut Site,
    half: Vec2,
    n: usize,
    [low, high]: [f32; 2],
    lo: impl Fn(Vec2) -> Option<f32>,
) {
    let trees: Vec<_> = (0..n)
        .filter_map(|i| {
            let p = Vec2::new(spread(i * 17 + 5), spread(i * 29 + 2)) - 0.5;
            let p = p * 2. * half;
            let h = low + (high - low) * spread(i * 7 + 1);
            lo(p).map(|y| (p, y - 0.3, h))
        })
        .collect();
    let top = |t: &(Vec2, f32, f32)| t.1 + t.2;
    let highest = trees.iter().map(top).fold(0., f32::max);
    let shown = s.steps(n, 2 * n / 3, n / 3);
    for (i, t) in trees.iter().enumerate() {
        if i < shown || top(t) == highest {
            forest_tree(s, t.0, t.1, t.2, i);
        }
    }
}

/// A straight trunk and a crown of two or three clumps.
pub fn forest_tree(s: &mut Site, p: Vec2, lo: f32, h: f32, seed: usize) {
    let n = s.steps(7, 5, 4);
    s.post(BARK, p, &[(0.03 * h, lo), (0.017 * h, lo + 0.75 * h)], n);
    let leaves = [LEAF, [78, 112, 52], [58, 88, 46]];
    for k in 0..s.steps(3, 2, 1) {
        let r = h * [0.2, 0.15, 0.13][k];
        let away = radial(seed * 5 + k * 3, 9) * if k == 0 { 0. } else { 0.15 * h };
        let y = lo + h * [1., 0.86, 0.76][k];
        let crown = [
            (0.3 * r, y - 1.5 * r),
            (r, y - 0.95 * r),
            (0.8 * r, y - 0.35 * r),
            (0., y),
        ];
        s.post(leaves[(seed + k) % 3], p + away, &crown, n);
    }
}
