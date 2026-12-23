//! Ship's timber: planks laid edge to edge, planks lapped one over the next, the bare grain of a
//! spar or a hollowed log, and boards under paint.
//!
//! The grain runs along `u`; `v` counts the boards, from the rail down on a hull's side. Both are
//! measured in boards ([`Wood::span_boards`]), so a dinghy's narrow strakes and a ship's broad ones
//! share a texture. As the natural surfaces' ([`crate::Natural`]), a texture holds the factor that
//! multiplies a paint, halved, with a mean of 1, so far off a boat keeps the paint's colour.

use super::{
    DETAIL_SCALE, Layer, Texel, fbm, hash3, layer_from_vec, mean_shade, normal_rough_layer,
    periodic_noise, ramp, texels, unit,
};

/// Boards across the planked textures, and board widths along them.
const BOARDS: f32 = 8.0;
const LONG: f32 = 16.0;

/// How a boat's wood lies.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Wood {
    /// Carvel: planks edge to edge, their seams caulked and payed with pitch.
    Planks,
    /// Clinker: each strake laps over the one below it and is riveted to it.
    Lapped,
    /// No joints: a spar, an oar or a log.
    Grain,
    /// Planks edge to edge under paint, which hides all but their seams.
    Painted,
}

impl Wood {
    /// Every wood, in order (`ALL[i] as usize == i`).
    pub const ALL: [Wood; 4] = [Wood::Planks, Wood::Lapped, Wood::Grain, Wood::Painted];

    /// What one texture spans, along the grain and across it, in board widths.
    pub fn span_boards(self) -> [f32; 2] {
        match self {
            Wood::Planks | Wood::Lapped | Wood::Painted => [LONG, BOARDS],
            Wood::Grain => [LONG, 4.0],
        }
    }

    fn relief(self) -> f32 {
        match self {
            Wood::Planks => 2.2,
            Wood::Lapped => 2.8,
            Wood::Grain => 1.6,
            Wood::Painted => 1.0,
        }
    }

    fn texel(self, u: f32, v: f32) -> Texel {
        match self {
            Wood::Planks => planks(u, v),
            Wood::Lapped => lapped(u, v),
            Wood::Grain => bare(u, v),
            Wood::Painted => painted(u, v),
        }
    }
}

/// A board's figure at `(u, v)`: its shade and its height, each about 0 to 1. `within` runs from
/// 0 to 1 across the board and `id` tells it from its neighbours.
fn figure(u: f32, v: f32, within: f32, id: u32) -> [f32; 2] {
    // Every board is cut from another part of the tree.
    let u = u + unit(hash3(id, 1, 301));
    // A knot in some of them, which the grain flows round.
    let knot_at = [
        unit(hash3(id, 2, 302)),
        0.25 + 0.5 * unit(hash3(id, 3, 303)),
    ];
    let along = (u - knot_at[0] + 0.5).rem_euclid(1.0) - 0.5;
    let away = (along * LONG * 0.55).hypot(within - knot_at[1]);
    let knotted = if hash3(id, 4, 304).is_multiple_of(3) {
        1.0
    } else {
        0.0
    };
    let bend = knotted * (-(away / 0.3).powi(2)).exp();
    let knot = knotted * (1.0 - ramp(0.05, 0.11, away));

    // The year rings, cut lengthwise: broad figure, wandering along the board.
    let wander = fbm(u, v, 3, 8, 2, 311);
    let ring = (within * 3.5 + 2.6 * wander + 1.4 * bend + unit(hash3(id, 5, 305))).fract();
    let late = ramp(0.35, 0.92, ring) * (1.0 - ramp(0.92, 1.0, ring));
    // Fibres and weathered checks: far longer than wide.
    let fibre = periodic_noise(u, v, 12, 96, 312);
    let check = ramp(0.74, 0.9, periodic_noise(u, v, 9, 64, 313));
    let shade = 1.08 - 0.30 * late + 0.22 * (fibre - 0.5) - 0.34 * check - 0.42 * knot;
    let height = 0.75 + 0.16 * late + 0.14 * (fibre - 0.5) - 0.45 * check + 0.1 * knot;
    [shade, height]
}

/// A shade as a texel: what is dark in wood is also redder, and weather greys what is light.
fn tinted(shade: f32, hue: f32, height: f32) -> Texel {
    Texel {
        shade: [
            shade * (1.0 + 0.05 * hue),
            shade * (0.99 - 0.01 * hue),
            shade * (0.96 - 0.09 * hue),
        ],
        height,
        rough: 0.8,
    }
}

/// The board under `v`: its index and how far across it, 0 to 1.
fn board(v: f32) -> (u32, f32) {
    let y = v.rem_euclid(1.0) * BOARDS;
    (y as u32 % BOARDS as u32, y.fract())
}

/// How a board's tone (a factor) and hue (−1 grey to 1 red) differ from its neighbours'.
fn tone(id: u32, seed: u32) -> [f32; 2] {
    [
        0.84 + 0.32 * unit(hash3(id, 6, seed)),
        2.0 * unit(hash3(id, 7, seed)) - 1.0,
    ]
}

/// The distance, in boards, from the nearest of the points `every` boards along.
fn from_nearest(u: f32, every: f32) -> f32 {
    let x = u * LONG / every;
    (x - x.round()).abs() * every
}

fn planks(u: f32, v: f32) -> Texel {
    let (k, within) = board(v);
    let edge = within.min(1.0 - within);
    // Butts are kept well apart on neighbouring strakes.
    let butt_at = (k as f32 * 3.0 + 0.8 * unit(hash3(k, 8, 321))) / BOARDS;
    let along = (u - butt_at + 0.5).rem_euclid(1.0) - 0.5;
    let butt = along.abs() * LONG;
    let [shade, height] = figure(u, v, within, k);
    let [tone, hue] = tone(k, 322);
    // The planks that meet at the butt differ most there.
    let tone = tone * (1.0 + 0.09 * along.signum() * (1.0 - 2.0 * along.abs()));

    let seam = 1.0 - ramp(0.022, 0.055, edge);
    let gap = seam.max(1.0 - ramp(0.015, 0.045, butt));
    // Treenails at every frame, and a pair each side of a butt.
    let peg_v = (within - 0.24).abs().min((within - 0.76).abs());
    let peg_u = from_nearest(u, 2.0).min((butt - 0.16).abs());
    let peg = 1.0 - ramp(0.035, 0.062, peg_u.hypot(peg_v));
    // Pitch and damp creep from the seams over the plank.
    let grime = (1.0 - ramp(0.0, 0.22, edge)) * fbm(u, v, 8, 16, 2, 323);

    let shade = shade * tone * (1.0 - 0.24 * grime) * (1.0 - 0.3 * peg);
    let mut texel = tinted(shade * (1.0 - 0.78 * gap), hue, 0.0);
    let round = 1.0 - (2.0 * within - 1.0).powi(4);
    texel.height = (0.45 + 0.25 * round + 0.3 * height) * (1.0 - 0.75 * gap) - 0.1 * peg;
    texel
}

fn lapped(u: f32, v: f32) -> Texel {
    // Across the strake from under the lap above it (0) to its own lower edge (1).
    let (k, within) = board(v);
    let [shade, height] = figure(u, v, within, k + 40);
    let [tone, hue] = tone(k, 331);
    let shadow = 1.0 - ramp(0.02, 0.15, within);
    let edge = ramp(0.93, 0.98, within);
    // Rivets clench the lap through both strakes.
    let rivet = 1.0 - ramp(0.03, 0.058, from_nearest(u, 0.8).hypot(within - 0.86));

    let shade = shade * tone * (1.0 - 0.72 * shadow) * (1.0 + 0.16 * edge) * (1.0 - 0.45 * rivet);
    let mut texel = tinted(shade, hue, 0.0);
    texel.height = 0.1 + 0.62 * within + 0.18 * height + 0.12 * rivet;
    texel
}

fn bare(u: f32, v: f32) -> Texel {
    // One piece of wood: the figure wraps round it, so it must close on itself.
    let wander = fbm(u, v, 2, 3, 3, 341);
    let ring = (v * 9.0 + 3.0 * wander).fract();
    let late = ramp(0.35, 0.9, ring) * (1.0 - ramp(0.9, 1.0, ring));
    let fibre = periodic_noise(u, v, 10, 72, 342);
    let check = ramp(0.7, 0.86, periodic_noise(u, v, 6, 28, 343));
    // The dull scallops an adze leaves.
    let scallop = fbm(u, v, 16, 6, 2, 344);
    let shade = 1.05 - 0.26 * late + 0.22 * (fibre - 0.5) - 0.42 * check + 0.22 * (scallop - 0.5);
    let height = 0.6 + 0.12 * late + 0.14 * (fibre - 0.5) - 0.45 * check + 0.3 * (scallop - 0.5);
    tinted(shade, 2.0 * wander - 1.0, height)
}

fn painted(u: f32, v: f32) -> Texel {
    let (_, within) = board(v);
    let seam = 1.0 - ramp(0.01, 0.06, within.min(1.0 - within));
    let weather = fbm(u, v, 6, 6, 3, 351);
    let streak = periodic_noise(u, v, 10, 64, 352);
    let shade = (0.96 + 0.08 * weather + 0.03 * (streak - 0.5)) * (1.0 - 0.2 * seam);
    let round = 1.0 - (2.0 * within - 1.0).powi(4);
    tinted(shade, 0.0, 0.6 + 0.12 * round + 0.06 * streak - 0.25 * seam)
}

/// A wood's mip-0 layers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WoodTexture {
    /// The factor over the texture's mean, halved ([`DETAIL_SCALE`]), in linear light; opaque.
    pub shade: Layer,
    pub normal_rough: Layer,
}

pub fn wood_texture(wood: Wood) -> WoodTexture {
    let all = texels(|u, v| wood.texel(u, v));
    let mean = mean_shade(&all);
    let byte = |factor: f32| (factor / DETAIL_SCALE * 255.0).round().clamp(0.0, 255.0) as u8;
    let shade = all
        .iter()
        .map(|t| {
            let [r, g, b] = [0, 1, 2].map(|k| byte(t.shade[k] / mean[k]));
            [r, g, b, 255]
        })
        .collect();
    WoodTexture {
        shade: layer_from_vec(shade),
        normal_rough: normal_rough_layer(&all, wood.relief()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TEXTURE_PX, decode_detail};

    const N: usize = TEXTURE_PX as usize;

    #[test]
    fn every_wood_tiles_seamlessly() {
        for wood in Wood::ALL {
            for k in 0..N {
                let w = (k as f32 + 0.5) / N as f32;
                let e = 0.5 / N as f32;
                for (a, b) in [
                    (wood.texel(e, w), wood.texel(1.0 + e, w)),
                    (wood.texel(w, e), wood.texel(w, 1.0 + e)),
                ] {
                    for (x, y) in a.shade.iter().zip(b.shade) {
                        assert!((x - y).abs() < 2e-2, "{wood:?} at {w}: {x} {y}");
                    }
                    assert!((a.height - b.height).abs() < 2e-2, "{wood:?} at {w}");
                }
            }
        }
    }

    #[test]
    fn the_mean_is_one_and_the_grain_shows() {
        for wood in Wood::ALL {
            let texture = wood_texture(wood);
            let factors: Vec<[f32; 3]> = texture.shade.iter().map(|t| decode_detail(*t)).collect();
            for k in 0..3 {
                let mean = factors.iter().map(|f| f[k]).sum::<f32>() / factors.len() as f32;
                assert!((mean - 1.0).abs() < 0.01, "{wood:?}: {mean}");
            }
            let spread = factors.iter().map(|f| (f[1] - 1.0).powi(2)).sum::<f32>();
            let spread = (spread / factors.len() as f32).sqrt();
            let plain = wood == Wood::Painted;
            let shows = if plain { 0.01..0.08 } else { 0.12..0.4 };
            assert!(shows.contains(&spread), "{wood:?}: {spread}");
            assert_eq!(texture, wood_texture(wood), "{wood:?}");
        }
    }

    /// Wood changes slowly along its grain and fast across it.
    #[test]
    fn the_grain_runs_along_u() {
        for wood in Wood::ALL {
            let shade = wood_texture(wood).shade;
            let at = |col: usize, row: usize| f32::from(shade[(row % N) * N + col % N][1]);
            let step = |dc: usize, dr: usize| -> f32 {
                (0..N * N)
                    .map(|i| (at(i % N + dc, i / N + dr) - at(i % N, i / N)).abs())
                    .sum()
            };
            assert!(step(0, 1) > 2.0 * step(1, 0), "{wood:?}");
        }
    }

    #[test]
    fn planks_have_dark_seams_and_laps_cast_a_shadow() {
        let row = |wood: Wood, within: f32| {
            let v = (3.0 + within) / BOARDS;
            (0..N)
                .map(|k| wood.texel((k as f32 + 0.5) / N as f32, v).shade[1])
                .sum::<f32>()
                / N as f32
        };
        assert!(row(Wood::Planks, 0.0) < 0.4 * row(Wood::Planks, 0.4));
        assert!(row(Wood::Lapped, 0.02) < 0.5 * row(Wood::Lapped, 0.5));
        assert!(row(Wood::Lapped, 0.97) > row(Wood::Lapped, 0.1));
    }
}
