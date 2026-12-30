//! The logos on people's shirts, as layers over [`crate::people::people_layers`]: their colours,
//! and how solid they are in alpha. Megawatt Mogul's is on its substations and transformers too.
//!
//! `tools/bakers/bake_shirt_logos.py` makes them from the icons of Time Fly, Tijara
//! Tides and Megawatt Mogul.
use crate::{Layer, TEXTURE_PX, rgba_layer};

/// The baked pictures' side (texels): 256 colours, an index a texel, how solid each is.
const SIDE: usize = 128;
type Baked = [u8; 768 + 2 * SIDE * SIDE];
const MEGAWATT_MOGUL: &Baked = include_bytes!("logos/megawatt_mogul.idx");
const LOGOS: [&Baked; 3] = [
    include_bytes!("logos/time_fly.idx"),
    include_bytes!("logos/tijara_tides.idx"),
    MEGAWATT_MOGUL,
];

/// Time Fly's, Tijara Tides' and Megawatt Mogul's.
pub fn logo_layers() -> [Layer; 3] {
    LOGOS.map(layer)
}

/// Megawatt Mogul's alone.
pub fn megawatt_mogul_layer() -> Layer {
    layer(MEGAWATT_MOGUL)
}

fn layer(baked: &Baked) -> Layer {
    let (colours, rest) = baked.split_at(768);
    let (texels, solid) = rest.split_at(SIDE * SIDE);
    let texel = |x: usize, y: usize| {
        let k = y.min(SIDE - 1) * SIDE + x.min(SIDE - 1);
        let from = 3 * usize::from(texels[k]);
        [
            colours[from],
            colours[from + 1],
            colours[from + 2],
            solid[k],
        ]
    };
    rgba_layer(|x, y| {
        // Between the four baked texels around it.
        let along = |v: u32| {
            let v = (v as f32 + 0.5) * SIDE as f32 / TEXTURE_PX as f32 - 0.5;
            (v.max(0.0) as usize, v.max(0.0).fract())
        };
        let ((i, s), (j, t)) = (along(x), along(y));
        let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| texel(i + a, j + b));
        [0, 1, 2, 3].map(|c| {
            let [a, b, d, e] = four.map(|p| f32::from(p[c]));
            let (top, foot) = (a + (b - a) * s, d + (e - d) * s);
            (top + (foot - top) * t).round() as u8
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each is clear at its rim, where the shirt goes on, and solid in the middle.
    #[test]
    fn logos_are_solid_within_a_clear_rim() {
        let n = TEXTURE_PX as usize;
        for layer in logo_layers() {
            for k in 0..n {
                for at in [k, (n - 1) * n + k, k * n, k * n + n - 1] {
                    assert!(layer[at][3] < 12, "{:?}", layer[at]);
                }
            }
            assert!(layer[n / 2 * n + n / 2][3] > 250);
            let solid = layer.iter().filter(|t| t[3] > 200).count();
            assert!(solid > n * n * 2 / 5, "{solid}");
        }
    }
}
