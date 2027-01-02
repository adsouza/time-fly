//! People's skin, hair and clothes ([`people_layers`]): what the shell lays over their colours, so
//! that a smooth cartoon's face still has pores and its hair strands.
//!
//! One texel holds all of it: the slope of the relief in red and green, the shade (a factor of the
//! colour, halved, whose mean is 1) in blue, and the roughness in alpha.
use std::f32::consts::{PI, TAU};

use crate::{
    DETAIL_SCALE, Layer, Texel, fbm, layer_from_vec, mean_shade, normal_rough_layer,
    periodic_noise, ramp, texels, unit, worley,
};

/// The surfaces, in the order of their layers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Skin,
    /// Straight and wavy hair: long strands down `v`.
    Strands,
    /// Curly hair: ringlets side by side, that hang down `v`.
    Curls,
    /// Tightly coiled hair.
    Coils,
    /// Cloth.
    Weave,
}

impl Surface {
    pub const ALL: [Surface; 5] = [
        Surface::Skin,
        Surface::Strands,
        Surface::Curls,
        Surface::Coils,
        Surface::Weave,
    ];

    fn relief(self) -> f32 {
        match self {
            Surface::Skin => 0.4,
            Surface::Strands => 2.4,
            Surface::Curls => 4.0,
            Surface::Coils => 2.8,
            Surface::Weave => 0.9,
        }
    }

    fn texel(self, u: f32, v: f32) -> Texel {
        match self {
            Surface::Skin => skin(u, v),
            Surface::Strands => strands(u, v),
            Surface::Curls => curls(u, v),
            Surface::Coils => coils(u, v),
            Surface::Weave => weave(u, v),
        }
    }
}

/// Pores in a skin that is a little uneven in colour, with fine creases between them. They are
/// darker than the skin round them, since on a sunlit cheek their relief alone doesn't show.
fn skin(u: f32, v: f32) -> Texel {
    let blotch = fbm(u, v, 3, 3, 3, 811) - 0.5;
    let cell = worley(u, v, 56, 823);
    let pore = 1.0 - ramp(0.06, 0.28, cell.f1);
    let deep = 0.25 + 0.75 * unit(cell.id);
    let crease = 1.0 - ramp(0.02, 0.2, cell.f2 - cell.f1);
    let shade = 1.0 + 0.10 * blotch - 0.12 * pore * deep - 0.025 * crease;
    let height = 0.6 - 0.28 * pore * deep - 0.08 * crease + 0.12 * fbm(u, v, 12, 12, 2, 829);
    Texel::grey(shade, height, 0.56 + 0.10 * blotch + 0.06 * pore)
}

/// Strands in locks: each has its own shade, and they part here and there.
fn strands(u: f32, v: f32) -> Texel {
    // A slow sway, so that no strand is ruled.
    let u = u + 0.016 * (TAU * v).sin() + 0.02 * (periodic_noise(u, v, 4, 3, 839) - 0.5);
    let lock = periodic_noise(u, v, 11, 1, 853);
    let fine = periodic_noise(u, v, 64, 2, 857);
    let finest = periodic_noise(u, v, 118, 3, 859);
    let gap = 1.0 - ramp(0.1, 0.34, lock);
    let glint = ramp(0.6, 0.95, fine) * (0.5 + 0.5 * finest);
    let shade = 0.5 + 0.55 * lock + 0.4 * fine + 0.2 * finest + 0.9 * glint - 0.3 * gap;
    let height = 0.45 * lock + 0.35 * fine + 0.15 * finest - 0.2 * gap;
    Texel::grey(shade, height, 0.4 + 0.2 * fine)
}

/// Ringlets: strands that wind round and round in columns, each a little out of step.
fn curls(u: f32, v: f32) -> Texel {
    const COLUMNS: f32 = 5.0;
    const TURNS: f32 = 4.0;
    let sway = u * COLUMNS + 0.17 * (TAU * (2.0 * v + u.floor())).sin();
    let column = sway.floor().rem_euclid(COLUMNS);
    let own = unit(crate::hash3(column as u32, 7, 863));
    let across = 2.0 * (sway - sway.floor()) - 1.0;
    let round = (1.0 - across * across).max(0.0).sqrt();
    // The strands go round the ringlet aslant.
    let wind = v * TURNS + own + 0.36 * across.asin() / PI * 2.0;
    let turn = 0.5 + 0.5 * (TAU * wind).sin();
    let hairs = periodic_noise(wind / TURNS, across * 0.5 + 0.5, 36, 3, 877);
    let shade = 0.25 + 0.5 * round + 0.75 * turn * round + 0.45 * hairs * round;
    let height = 0.55 * round + 0.4 * turn * round + 0.08 * hairs;
    Texel::grey(shade, height, 0.42 + 0.2 * (1.0 - round))
}

/// Tight coils: little springs heaped every way.
fn coils(u: f32, v: f32) -> Texel {
    let bent = |seed| 0.012 * (periodic_noise(u, v, 9, 9, seed) - 0.5);
    let cell = worley(u + bent(881), v + bent(883), 17, 887);
    let own = unit(cell.id);
    // Each is a ring round its middle.
    let ring = 0.5 + 0.5 * (TAU * (cell.f1 * 2.1 + own)).cos();
    let edge = ramp(0.0, 0.22, cell.f2 - cell.f1);
    let fuzz = periodic_noise(u, v, 90, 90, 907);
    let shade = 0.3 + (0.35 * own + 0.75 * ring + 0.25) * edge + 0.35 * fuzz;
    let height = (0.3 + 0.45 * ring + 0.2 * own) * edge + 0.1 * fuzz;
    Texel::grey(shade, height, 0.72 + 0.15 * fuzz)
}

/// A plain weave, over one and under one.
fn weave(u: f32, v: f32) -> Texel {
    const THREADS: f32 = 26.0;
    let (x, y) = (u * THREADS, v * THREADS);
    let over = (x.floor() + y.floor()).rem_euclid(2.0) < 1.0;
    let across = |t: f32| 1.0 - (2.0 * (t - t.floor()) - 1.0).powi(2);
    let (thread, along) = if over {
        (across(x), across(y))
    } else {
        (across(y), across(x))
    };
    let slub = fbm(u, v, 8, 8, 3, 911) - 0.5;
    let height = 0.6 * thread.sqrt() + 0.3 * along;
    Texel::grey(0.84 + 0.2 * height + 0.24 * slub, height, 0.9)
}

/// The surfaces' mip-0 layers, in [`Surface::ALL`]'s order.
pub fn people_layers() -> [Layer; Surface::ALL.len()] {
    Surface::ALL.map(|surface| {
        let all = texels(|u, v| surface.texel(u, v));
        let [mean, ..] = mean_shade(&all);
        let slopes = normal_rough_layer(&all, surface.relief());
        let packed = slopes.iter().zip(&all).map(|(slope, texel)| {
            let shade = texel.shade[0] / mean / DETAIL_SCALE * 255.0;
            [
                slope[0],
                slope[1],
                shade.round().clamp(0.0, 255.0) as u8,
                slope[3],
            ]
        });
        layer_from_vec(packed.collect())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TEXTURE_PX;

    const N: usize = TEXTURE_PX as usize;

    /// How much one texel's shade differs from the next's along `[u, v]`, on average.
    fn rough(layer: &Layer, [du, dv]: [usize; 2]) -> f32 {
        let at = |i: usize, j: usize| f32::from(layer[(j % N) * N + i % N][2]);
        let steps = (0..N * N).map(|k| (at(k % N + du, k / N + dv) - at(k % N, k / N)).abs());
        steps.sum::<f32>() / (N * N) as f32
    }

    #[test]
    fn every_surface_repeats_and_keeps_its_colour() {
        for (surface, layer) in Surface::ALL.into_iter().zip(people_layers()) {
            let mean = layer.iter().map(|t| f32::from(t[2])).sum::<f32>() / layer.len() as f32;
            assert!((mean - 127.5).abs() < 5.0, "{surface:?} {mean}");
            // No seam: over the edge it changes about as much as anywhere.
            let seam: f32 = (0..N)
                .map(|j| (f32::from(layer[j * N][2]) - f32::from(layer[j * N + N - 1][2])).abs())
                .sum::<f32>()
                / N as f32;
            assert!(
                seam < 2.5 * rough(&layer, [1, 0]) + 2.0,
                "{surface:?} {seam}"
            );
            let seam: f32 = (0..N)
                .map(|i| (f32::from(layer[i][2]) - f32::from(layer[(N - 1) * N + i][2])).abs())
                .sum::<f32>()
                / N as f32;
            assert!(
                seam < 2.5 * rough(&layer, [0, 1]) + 2.0,
                "{surface:?} {seam}"
            );
        }
    }

    #[test]
    fn strands_run_down_and_skin_is_the_same_every_way() {
        let [skin, strands, curls, coils, _] = people_layers();
        assert!(rough(&strands, [1, 0]) > 4.0 * rough(&strands, [0, 1]));
        let even = rough(&skin, [1, 0]) / rough(&skin, [0, 1]);
        assert!((0.8..1.25).contains(&even), "{even}");
        // Hair is livelier than skin.
        for hair in [&strands, &curls, &coils] {
            let (hair, skin) = (rough(hair, [1, 0]), rough(&skin, [1, 0]));
            assert!(hair > 1.1 * skin, "{hair} {skin}");
        }
    }

    #[test]
    fn pores_are_darker_than_the_skin_round_them() {
        let [skin, ..] = people_layers();
        let dark = skin.iter().filter(|t| f32::from(t[2]) < 0.94 * 127.5);
        let share = dark.count() as f32 / skin.len() as f32;
        assert!((0.01..0.2).contains(&share), "{share}");
        let harsh = skin.iter().filter(|t| f32::from(t[2]) < 0.82 * 127.5);
        let harsh_share = harsh.count() as f32 / skin.len() as f32;
        assert!(harsh_share < 0.01, "{harsh_share}");
    }
}
