//! One thing to find in each of ten great forests of South and Southeast Asia: two waterfalls, a
//! plateau in flower, a hunting lodge, a wooden temple by a meadow, a salt lick, the largest and
//! the tallest flower, a walk over a swamp of dragons, a glacier on the equator and a wood no
//! taller than a child.
use super::falls::Fall;
use super::greek::TIMBER;
use super::greek::order::spread;
use super::*;

mod cascades;
mod glade;
mod heights;
mod houses;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "haew-narok" => cascades::plunge(s),
        "pala-u" => cascades::steps(s),
        "kaas-plateau" => heights::flowers(s),
        "carstensz-glacier" => heights::glacier(s),
        "hamiguitan" => heights::pygmy_wood(s),
        "kasara-durbar" => houses::lodge(s),
        "shangchul-mahadev" => houses::temple(s),
        "rinca-dragon-walk" => houses::walk(s),
        "sako-rafflesia" => glade::giants(s),
        "huai-kha-khaeng-lick" => glade::salt_lick(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The forest floor, and moss and grass where the sun gets in.
const FLOOR: Colour = [96, 98, 58];
const GRASS: Colour = [104, 124, 66];
const BARK: Colour = [122, 104, 84];
const LEAF: Colour = [64, 100, 48];
const ROCK: Colour = [122, 116, 102];
const WET: Colour = [82, 80, 74];
const WATER: Colour = [70, 122, 118];
const DARK: Colour = [46, 40, 36];
/// The top of the ground each model lays, clear of the pad it stands on.
const LOW: f32 = 0.66;

/// Slow waves with no straight lines in them, between -1 and 1.
fn waves(p: Vec2) -> f32 {
    0.5 * (0.9 * p.x + 1.3 * (0.6 * p.y).sin()).sin()
        + 0.3 * (1.7 * p.y - 0.8 * p.x + 0.7).sin()
        + 0.2 * (2.9 * p.x + 2.3 * p.y).sin()
}

/// 0 at `a`, 1 at `b`, with no corner at either.
fn eased(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Site<'_> {
    /// Forest trees `[low, high]` tall over `half`, where `lo` gives them ground. The highest
    /// stands at every distance.
    fn rain_forest(
        &mut self,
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
        let shown = self.steps(n, 2 * n / 3, n / 3);
        for (i, t) in trees.iter().enumerate() {
            if i < shown || top(t) == highest {
                self.forest_tree(t.0, t.1, t.2, i);
            }
        }
    }

    /// A straight trunk and a crown of two or three clumps.
    fn forest_tree(&mut self, p: Vec2, lo: f32, h: f32, seed: usize) {
        let n = self.steps(7, 5, 4);
        self.post(BARK, p, &[(0.03 * h, lo), (0.017 * h, lo + 0.75 * h)], n);
        let leaves = [LEAF, [78, 112, 52], [58, 88, 46]];
        for k in 0..self.steps(3, 2, 1) {
            let r = h * [0.2, 0.15, 0.13][k];
            let away = radial(seed * 5 + k * 3, 9) * if k == 0 { 0. } else { 0.15 * h };
            let y = lo + h * [1., 0.86, 0.76][k];
            let crown = [
                (0.3 * r, y - 1.5 * r),
                (r, y - 0.95 * r),
                (0.8 * r, y - 0.35 * r),
                (0., y),
            ];
            self.post(leaves[(seed + k) % 3], p + away, &crown, n);
        }
    }
}
